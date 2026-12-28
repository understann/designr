use anyhow::{Context, Result, bail};
use deisgnr_core::{
    Element, Fill, ProjectHandle, Slide, build_sized_deck, create_new_project_dir,
    list_local_images,
};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn percent_encode_query_value(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 16);
    for &b in input.as_bytes() {
        let unreserved = b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~');
        if unreserved {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

/// Wake or launch the `designr` Mac app on `<dir>` via `designr://open?path=...`,
/// falling back to `open -a designr <dir>` if the URL scheme isn't registered yet.
pub fn open_project_in_designr(dir: &Path) -> Result<String> {
    let (handle, _) = ProjectHandle::open_or_create(dir)?;
    let abs = std::fs::canonicalize(&handle.root).unwrap_or(handle.root);
    let abs_str = abs.to_string_lossy();
    let url = format!("designr://open?path={}", percent_encode_query_value(&abs_str));

    #[cfg(target_os = "macos")]
    {
        let status = Command::new("open").arg(&url).status();
        if let Ok(s) = status {
            if s.success() {
                return Ok(format!("Opened {} in designr via {}", abs.display(), url));
            }
        }
        let fallback = Command::new("open")
            .args(["-a", "designr"])
            .arg(&abs)
            .status();
        if let Ok(s) = fallback {
            if s.success() {
                return Ok(format!("Opened {} in designr", abs.display()));
            }
        }
        bail!(
            "Could not launch designr automatically. Open manually with: open \"{url}\" or designr \"{}\"",
            abs.display()
        );
    }

    #[cfg(not(target_os = "macos"))]
    {
        Ok(format!(
            "Project ready at {} (URL: {})",
            abs.display(),
            url
        ))
    }
}

/// Run the newline-delimited JSON-RPC 2.0 MCP server over stdio.
pub fn run_mcp_stdio() -> Result<()> {
    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut out = stdout.lock();

    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let msg: Value = match serde_json::from_str(trimmed) {
            Ok(v) => v,
            Err(err) => {
                let resp = json!({
                    "jsonrpc": "2.0",
                    "id": Value::Null,
                    "error": {
                        "code": -32700,
                        "message": format!("Parse error: {err}")
                    }
                });
                writeln!(out, "{}", serde_json::to_string(&resp)?)?;
                out.flush()?;
                continue;
            }
        };

        if let Some(resp) = handle_jsonrpc_message(&msg) {
            writeln!(out, "{}", serde_json::to_string(&resp)?)?;
            out.flush()?;
        }
    }
    Ok(())
}

pub fn handle_jsonrpc_message(msg: &Value) -> Option<Value> {
    let id = msg.get("id").cloned();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or_else(|| json!({}));

    // Notifications have no id and expect no response
    if id.is_none() || method.starts_with("notifications/") {
        return None;
    }
    let id = id.unwrap_or(Value::Null);

    match method {
        "initialize" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "designr-mcp",
                    "version": env!("CARGO_PKG_VERSION")
                }
            }
        })),
        "ping" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {}
        })),
        "tools/list" => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": {
                "tools": mcp_tool_definitions()
            }
        })),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params
                .get("arguments")
                .cloned()
                .unwrap_or_else(|| json!({}));
            let result = match dispatch_tool(name, &args) {
                Ok(text) => json!({
                    "content": [{ "type": "text", "text": text }],
                    "isError": false
                }),
                Err(err) => json!({
                    "content": [{ "type": "text", "text": format!("Error: {err}") }],
                    "isError": true
                }),
            };
            Some(json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": result
            }))
        }
        other => Some(json!({
            "jsonrpc": "2.0",
            "id": id,
            "error": {
                "code": -32601,
                "message": format!("Method not found: {other}")
            }
        })),
    }
}

fn mcp_tool_definitions() -> Value {
    json!([
        {
            "name": "create_deck",
            "description": "Create a new designr slide project folder with deck.designr.json and optionally wake/open it in the designr Mac app.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "title": { "type": "string", "description": "Deck title" },
                    "dir": { "type": "string", "description": "Optional target project directory path (defaults to ~/Documents/designr/<slug>)" },
                    "width": { "type": "number", "description": "Canvas width in px (default 1920)" },
                    "height": { "type": "number", "description": "Canvas height in px (default 1080)" },
                    "open": { "type": "boolean", "description": "Whether to wake/focus designr on the created deck (default true)" }
                },
                "required": ["title"]
            }
        },
        {
            "name": "inspect_deck",
            "description": "Read a designr project's deck metadata, slides, elements, and local assets.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "dir": { "type": "string", "description": "Project directory path" }
                },
                "required": ["dir"]
            }
        },
        {
            "name": "add_slide",
            "description": "Add a new slide to an existing designr deck (hot-reloads live if open in designr).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "dir": { "type": "string", "description": "Project directory path" },
                    "name": { "type": "string", "description": "Slide name/title" },
                    "background": { "type": "object", "description": "Optional Fill object, e.g. {\"type\":\"solid\",\"color\":\"#FFFFFF\"}" },
                    "notes": { "type": "string", "description": "Optional speaker notes" },
                    "elements": { "type": "array", "description": "Optional array of designr Element objects" },
                    "index": { "type": "integer", "description": "Optional 0-based insertion index (defaults to appending at end)" }
                },
                "required": ["dir", "name"]
            }
        },
        {
            "name": "update_slide",
            "description": "Update an existing slide by slide_id or 0-based slide_index (hot-reloads live if open in designr).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "dir": { "type": "string", "description": "Project directory path" },
                    "slide_id": { "type": "string", "description": "Target slide id" },
                    "slide_index": { "type": "integer", "description": "Target 0-based slide index (used if slide_id is omitted)" },
                    "name": { "type": "string", "description": "Optional new slide name" },
                    "background": { "type": "object", "description": "Optional new Fill object" },
                    "notes": { "type": "string", "description": "Optional new speaker notes" },
                    "elements": { "type": "array", "description": "Optional full replacement array of Element objects" }
                },
                "required": ["dir"]
            }
        },
        {
            "name": "open_in_designr",
            "description": "Wake and focus the designr Mac app on a project folder.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "dir": { "type": "string", "description": "Project directory path" }
                },
                "required": ["dir"]
            }
        }
    ])
}

fn dispatch_tool(name: &str, args: &Value) -> Result<String> {
    match name {
        "create_deck" => tool_create_deck(args),
        "inspect_deck" => tool_inspect_deck(args),
        "add_slide" => tool_add_slide(args),
        "update_slide" => tool_update_slide(args),
        "open_in_designr" => {
            let dir = required_dir(args)?;
            open_project_in_designr(&dir)
        }
        other => bail!("Unknown tool: {other}"),
    }
}

fn required_dir(args: &Value) -> Result<PathBuf> {
    let raw = args
        .get("dir")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .context("missing required string argument 'dir'")?;
    Ok(PathBuf::from(raw))
}

fn tool_create_deck(args: &Value) -> Result<String> {
    let title = args
        .get("title")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .context("missing required string argument 'title'")?;
    let width = args
        .get("width")
        .and_then(Value::as_f64)
        .unwrap_or(1920.0) as f32;
    let height = args
        .get("height")
        .and_then(Value::as_f64)
        .unwrap_or(1080.0) as f32;
    let should_open = args.get("open").and_then(Value::as_bool).unwrap_or(true);

    let dir = match args
        .get("dir")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(custom) => PathBuf::from(custom),
        None => {
            let base = dirs::document_dir()
                .unwrap_or_else(|| PathBuf::from("."))
                .join("designr");
            create_new_project_dir(&base, title)
        }
    };

    let (mut handle, _) = ProjectHandle::open_or_create(&dir)?;
    let deck = build_sized_deck(title, width.clamp(200.0, 8192.0), height.clamp(200.0, 8192.0));
    handle.save(&deck)?;

    let abs = std::fs::canonicalize(&handle.root).unwrap_or(handle.root.clone());
    let open_status = if should_open {
        open_project_in_designr(&abs).unwrap_or_else(|e| format!("Created (open skipped: {e})"))
    } else {
        "Created without opening app".into()
    };

    Ok(serde_json::to_string_pretty(&json!({
        "dir": abs.to_string_lossy(),
        "deck_path": handle.deck_path().to_string_lossy(),
        "title": deck.title,
        "width": deck.width,
        "height": deck.height,
        "slide_count": deck.slides.len(),
        "status": open_status
    }))?)
}

fn tool_inspect_deck(args: &Value) -> Result<String> {
    let dir = required_dir(args)?;
    let (handle, deck) = ProjectHandle::open_or_create(&dir)?;
    let assets: Vec<String> = list_local_images(&handle.assets_dir())
        .into_iter()
        .filter_map(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| format!("assets/{n}"))
        })
        .collect();

    Ok(serde_json::to_string_pretty(&json!({
        "dir": handle.root.to_string_lossy(),
        "deck_path": handle.deck_path().to_string_lossy(),
        "deck": deck,
        "assets": assets
    }))?)
}

fn tool_add_slide(args: &Value) -> Result<String> {
    let dir = required_dir(args)?;
    let name = args
        .get("name")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .context("missing required string argument 'name'")?;

    let (mut handle, mut deck) = ProjectHandle::open_or_create(&dir)?;
    let mut slide = Slide::blank(name);

    if let Some(bg_val) = args.get("background") {
        slide.background =
            serde_json::from_value::<Fill>(bg_val.clone()).context("invalid 'background' Fill")?;
    }
    if let Some(notes) = args.get("notes").and_then(Value::as_str) {
        slide.notes = notes.to_string();
    }
    if let Some(els_val) = args.get("elements") {
        slide.elements = serde_json::from_value::<Vec<Element>>(els_val.clone())
            .context("invalid 'elements' array")?;
    }

    let slide_id = slide.id.clone();
    let insert_idx = match args.get("index").and_then(Value::as_u64) {
        Some(idx) => (idx as usize).min(deck.slides.len()),
        None => deck.slides.len(),
    };
    deck.slides.insert(insert_idx, slide);

    let errors = deck.validate();
    if !errors.is_empty() {
        bail!("Deck validation failed: {}", errors.join("; "));
    }
    handle.save(&deck)?;

    Ok(serde_json::to_string_pretty(&json!({
        "slide_id": slide_id,
        "slide_index": insert_idx,
        "slide_count": deck.slides.len()
    }))?)
}

fn tool_update_slide(args: &Value) -> Result<String> {
    let dir = required_dir(args)?;
    let (mut handle, mut deck) = ProjectHandle::open_or_create(&dir)?;

    let target_idx = if let Some(sid) = args.get("slide_id").and_then(Value::as_str) {
        deck.slides
            .iter()
            .position(|s| s.id == sid)
            .with_context(|| format!("slide_id '{sid}' not found"))?
    } else if let Some(idx) = args.get("slide_index").and_then(Value::as_u64) {
        let idx = idx as usize;
        if idx >= deck.slides.len() {
            bail!(
                "slide_index {idx} out of bounds (deck has {} slides)",
                deck.slides.len()
            );
        }
        idx
    } else {
        bail!("provide either 'slide_id' or 'slide_index'");
    };

    let slide = &mut deck.slides[target_idx];
    if let Some(name) = args.get("name").and_then(Value::as_str) {
        slide.name = name.to_string();
    }
    if let Some(bg_val) = args.get("background") {
        slide.background =
            serde_json::from_value::<Fill>(bg_val.clone()).context("invalid 'background' Fill")?;
    }
    if let Some(notes) = args.get("notes").and_then(Value::as_str) {
        slide.notes = notes.to_string();
    }
    if let Some(els_val) = args.get("elements") {
        slide.elements = serde_json::from_value::<Vec<Element>>(els_val.clone())
            .context("invalid 'elements' array")?;
    }
    let updated_id = slide.id.clone();

    let errors = deck.validate();
    if !errors.is_empty() {
        bail!("Deck validation failed: {}", errors.join("; "));
    }
    handle.save(&deck)?;

    Ok(serde_json::to_string_pretty(&json!({
        "slide_id": updated_id,
        "slide_index": target_idx,
        "slide_count": deck.slides.len()
    }))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mcp_initialize_and_list_tools() {
        let init = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {}
        }))
        .expect("init response");
        assert_eq!(init["result"]["serverInfo"]["name"], "designr-mcp");

        let list = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/list"
        }))
        .expect("tools/list response");
        let tools = list["result"]["tools"].as_array().expect("tools array");
        assert_eq!(tools.len(), 5);

        // Notifications must not emit a response
        assert!(handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        }))
        .is_none());
    }

    #[test]
    fn mcp_create_add_update_and_inspect_deck() {
        let dir = std::env::temp_dir().join(format!(
            "designr-mcp-test-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let dir_str = dir.to_string_lossy().to_string();

        // 1. create_deck (open: false for headless test)
        let create_resp = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 10,
            "method": "tools/call",
            "params": {
                "name": "create_deck",
                "arguments": {
                    "title": "MCP Pitch",
                    "dir": dir_str,
                    "width": 1920,
                    "height": 1080,
                    "open": false
                }
            }
        }))
        .expect("create response");
        assert_eq!(create_resp["result"]["isError"], false);

        // 2. add_slide
        let add_resp = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 11,
            "method": "tools/call",
            "params": {
                "name": "add_slide",
                "arguments": {
                    "dir": dir_str,
                    "name": "02 · Architecture",
                    "notes": "Key diagram"
                }
            }
        }))
        .expect("add response");
        assert_eq!(add_resp["result"]["isError"], false);
        let add_payload: Value =
            serde_json::from_str(add_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        let slide_id = add_payload["slide_id"].as_str().unwrap().to_string();
        assert_eq!(add_payload["slide_count"], 2);

        // 3. update_slide
        let upd_resp = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 12,
            "method": "tools/call",
            "params": {
                "name": "update_slide",
                "arguments": {
                    "dir": dir_str,
                    "slide_id": slide_id,
                    "name": "02 · Updated Architecture"
                }
            }
        }))
        .expect("update response");
        assert_eq!(upd_resp["result"]["isError"], false);

        // 4. inspect_deck
        let insp_resp = handle_jsonrpc_message(&json!({
            "jsonrpc": "2.0",
            "id": 13,
            "method": "tools/call",
            "params": {
                "name": "inspect_deck",
                "arguments": { "dir": dir_str }
            }
        }))
        .expect("inspect response");
        assert_eq!(insp_resp["result"]["isError"], false);
        let insp_payload: Value =
            serde_json::from_str(insp_resp["result"]["content"][0]["text"].as_str().unwrap())
                .unwrap();
        assert_eq!(insp_payload["deck"]["title"], "MCP Pitch");
        assert_eq!(
            insp_payload["deck"]["slides"][1]["name"],
            "02 · Updated Architecture"
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}

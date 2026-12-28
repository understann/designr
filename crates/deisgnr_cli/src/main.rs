mod mcp;

use anyhow::{Result, bail};
use deisgnr_core::{
    ElementKind, ProjectHandle, export_deck_pdf, export_deck_pngs, list_local_images,
};
use std::env;
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_usage();
        return Ok(());
    }

    match args[0].as_str() {
        "inspect" => {
            let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let (handle, deck) = ProjectHandle::open_or_create(&dir)?;
            println!("Deck: {} ({}x{}, {} slides)", deck.title, deck.width, deck.height, deck.slides.len());
            for (i, slide) in deck.slides.iter().enumerate() {
                println!("  [{}] {} (id: {}) — {} elements", i + 1, slide.name, slide.id, slide.elements.len());
                for el in &slide.elements {
                    let kind = match &el.kind {
                        ElementKind::Text { content, .. } => {
                            let preview: String = content.replace('\n', " ").chars().take(36).collect();
                            format!("text \"{preview}\"")
                        }
                        ElementKind::ImageFrame { mask, src, .. } => {
                            format!(
                                "image_frame({:?}, src={})",
                                mask,
                                src.as_deref().unwrap_or("none")
                            )
                        }
                        ElementKind::Shape { shape, .. } => format!("shape({:?})", shape),
                        ElementKind::Badge { label, .. } => format!("badge \"{label}\""),
                    };
                    println!(
                        "      - {} ({}) @ ({:.0},{:.0}) {:.0}x{:.0} [{}]",
                        el.id, el.name, el.x, el.y, el.w, el.h, kind
                    );
                }
            }
            let assets = list_local_images(&handle.assets_dir());
            println!("Assets ({}):", assets.len());
            for a in assets {
                if let Some(name) = a.file_name().and_then(|n| n.to_str()) {
                    println!("  - assets/{name}");
                }
            }
        }
        "validate" => {
            let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let (_, deck) = ProjectHandle::open_or_create(&dir)?;
            let errors = deck.validate();
            if errors.is_empty() {
                println!("OK: {} ({} slides valid)", deck.title, deck.slides.len());
            } else {
                for err in &errors {
                    eprintln!("ERROR: {err}");
                }
                bail!("Validation failed with {} error(s).", errors.len());
            }
        }
        "export" => {
            let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let (handle, deck) = ProjectHandle::open_or_create(&dir)?;
            let mut did_export = false;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "--pdf" => {
                        let out = PathBuf::from(args.get(i + 1).expect("missing path after --pdf"));
                        export_deck_pdf(&deck, Some(&handle.root), &out)?;
                        println!("Exported PDF -> {}", out.display());
                        did_export = true;
                        i += 2;
                    }
                    "--png" => {
                        let out_dir = PathBuf::from(args.get(i + 1).expect("missing dir after --png"));
                        let files = export_deck_pngs(&deck, Some(&handle.root), &out_dir, 1.0)?;
                        println!("Exported {} PNG slide(s) -> {}", files.len(), out_dir.display());
                        did_export = true;
                        i += 2;
                    }
                    other => bail!("Unknown flag: {other}"),
                }
            }
            if !did_export {
                bail!("Specify --pdf <out.pdf> and/or --png <out_dir>");
            }
        }
        "open" => {
            let dir = PathBuf::from(args.get(1).map(String::as_str).unwrap_or("."));
            let msg = mcp::open_project_in_designr(&dir)?;
            println!("{msg}");
        }
        "mcp" => {
            mcp::run_mcp_stdio()?;
        }
        _ => print_usage(),
    }
    Ok(())
}

fn print_usage() {
    println!("designr-cli — AI agent helper for designr slide projects");
    println!("  designr-cli inspect <project_dir>");
    println!("  designr-cli validate <project_dir>");
    println!("  designr-cli export <project_dir> [--pdf out.pdf] [--png out_dir]");
    println!("  designr-cli open <project_dir>");
    println!("  designr-cli mcp");
}

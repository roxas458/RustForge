use std::{path::Path, collections::BTreeMap};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("Usage: rustforge-cli analyze|ir|generate|database FILE [clang flags]")?;
    let file = args.next().ok_or("Missing file")?;
    match command.as_str() {
        "analyze" | "ir" | "generate" => {
            let ast = rustforge_core::clang_ast(Path::new(&file), &args.collect::<Vec<_>>())?;
            if command == "analyze" {
                println!("{}", serde_json::to_string_pretty(&rustforge_core::analyze_ast(&ast))?);
            } else {
                let records = rustforge_ir::records(&ast);
                if command == "ir" {
                    println!("{}", serde_json::to_string_pretty(&records)?);
                } else {
                    let mut counts = BTreeMap::new();
                    for r in &records { *counts.entry(r.name.as_str()).or_insert(0usize) += 1; }
                    for r in &records {
                        if counts[r.name.as_str()] != 1 {
                            eprintln!("Skipped {}: ambiguous name", r.name);
                            continue;
                        }
                        match rustforge_codegen::generate_record(r) {
                            Ok(code) => println!("{code}"),
                            Err(reason) => eprintln!("Skipped {}: {}", r.name, reason),
                        }
                    }
                }
            }
        }
        "database" => {
            for entry in rustforge_core::compilation_database(Path::new(&file))? {
                println!("{}: {}", entry.directory, entry.file);
            }
        }
        _ => return Err("Unknown command".into()),
    }
    Ok(())
}

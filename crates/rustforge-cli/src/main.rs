use std::{path::Path, collections::BTreeMap};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("Usage: rustforge-cli analyze|ir|generate|functions|graph|database|replay|validate|c2rust FILE [clang flags]")?;
    let file = args.next().ok_or("Missing file")?;
    match command.as_str() {
        "analyze" | "ir" | "generate" | "functions" | "graph" => {
            let ast = rustforge_core::clang_ast(Path::new(&file), &args.collect::<Vec<_>>())?;
            if command == "functions" {
                let nodes = ast["inner"].as_array().ok_or("missing translation unit")?;
                let mut generated = BTreeMap::new();
                for node in nodes {
                    if node["kind"] != "FunctionDecl" { continue; }
                    match rustforge_ir::functions::parse(node).and_then(|f| {
                        let code = rustforge_codegen::generate_function(&f)?;
                        Ok((f.name, code))
                    }) {
                        Ok((name, code)) => {
                            if generated.insert(name, code).is_some() { return Err("ambiguous function name".into()); }
                        }
                        Err(e) => eprintln!("Skipped {}: {e}", node["name"]),
                    }
                }
                if generated.is_empty() { return Err("no supported functions".into()); }
                for code in generated.values() { println!("{code}"); }
            } else if command == "graph" {
                println!("{}", serde_json::to_string_pretty(&rustforge_core::graph::from_ast(&ast))?);
            } else if command == "analyze" {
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
        "replay" => {
            for entry in rustforge_core::compilation_database(Path::new(&file))? {
                let ast = rustforge_core::replay::ast(&entry)?;
                println!("{}", serde_json::to_string(&rustforge_core::analyze_ast(&ast))?);
            }
        }
        "validate" => {
            let dir = std::env::temp_dir().join(format!("rustforge-{}-{}", std::process::id(), std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos()));
            std::fs::create_dir(&dir)?;
            let result = std::process::Command::new("rustc").args(["--edition=2021", "--crate-type=lib", "--emit=metadata", "-o"]).arg(dir.join("check.rmeta")).arg("--").arg(&file).status();
            std::fs::remove_dir_all(&dir)?;
            let status = result?;
            if !status.success() { return Err("Rust validation failed".into()); }
        }
        "c2rust" => {
            let database = std::fs::canonicalize(&file)?;
            let status = std::process::Command::new("c2rust").arg("transpile").arg(database).status()?;
            if !status.success() { return Err("C2Rust failed".into()); }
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

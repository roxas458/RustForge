use std::path::Path;
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let command = args.next().ok_or("Usage: rustforge-cli analyze FILE [clang flags] | database FILE")?;
    let file = args.next().ok_or("Missing file")?;
    match command.as_str() {
        "analyze" => {
            let ast = rustforge_core::clang_ast(Path::new(&file), &args.collect::<Vec<_>>())?;
            println!("{}", serde_json::to_string_pretty(&rustforge_core::analyze_ast(&ast))?);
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

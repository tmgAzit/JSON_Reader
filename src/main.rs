use std::env::args;
use std::fs;
use std::io::Result;

fn main() -> Result<()> {
    // arguments handling
    let args: Vec<_> = args().collect();

    if args.len() < 2 {
        eprintln!("Usage: <json>: {}", args[0]);
        std::process::exit(1);
    }

    // Read the file
    let source_path = &args[1];
    let file = fs::read_to_string(source_path)?;

    // Parse JSON
    let json_file: serde_json::Value = serde_json::from_str(&file)?;

    // Pretty JSON format
    let in_json_format = serde_json::to_string_pretty(&json_file)?;
    println!("{in_json_format}");

    Ok(())
}

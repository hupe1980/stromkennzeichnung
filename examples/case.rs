//! The label of a case in a JSON file, as a table: `cargo run --example case --features serde -- examples/case.json`.

use stromkennzeichnung::Case;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = std::env::args().nth(1).unwrap_or_else(|| "examples/case.json".to_owned());
    let case: Case = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    print!("{}", case.label()?);
    Ok(())
}

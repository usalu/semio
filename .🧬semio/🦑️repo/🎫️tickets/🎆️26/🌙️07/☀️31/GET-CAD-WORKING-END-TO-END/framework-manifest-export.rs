//! 🧬️ Runs the framework manifest schema exporter without compiling the consuming facade.

#[path = "../../../../../../../🧰️framework/🔨️modules/🧬️schema/📽️projection/🦀️.rs"]
mod schema_metadata;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    schema_metadata::validate()?;
    std::fs::write(std::env::args_os().nth(1).ok_or("missing output path")?, schema_metadata::render_typescript())?;
    Ok(())
}

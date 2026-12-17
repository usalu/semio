use std::io::{self, Read, Write};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut descriptor = Vec::new();
    io::stdin().read_to_end(&mut descriptor)?;
    let answer = semio_hub_trusted_catalog_descriptor::descriptor_open_targets_answer(&descriptor)?;
    io::stdout().write_all(&answer)?;
    Ok(())
}

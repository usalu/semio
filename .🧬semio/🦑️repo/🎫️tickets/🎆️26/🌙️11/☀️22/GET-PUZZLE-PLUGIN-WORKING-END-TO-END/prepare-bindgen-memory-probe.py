"""🧩 Prepare a ticket-local bindgen build that measures IR without optional DWARF mappings."""

from pathlib import Path
from shutil import copytree
import sys

ticket = Path(__file__).resolve().parent
sources = Path(".cache/b/r/m/cargo/home/registry/src")
walrus = next(sources.glob("*/walrus-0.27.2"))
probe = ticket / "🗑️generated" / "bindgen-memory"
copytree(walrus, probe / "walrus", dirs_exist_ok=True)

parser = probe / "walrus/src/module/functions/local_function/mod.rs"
source = parser.read_text()
before = "            instruction_mapping.insert(pos - code_address_offset, loc);"
assert source.count(before) == 1
source = source.replace(
    before,
    "            if module.config.generate_dwarf {\n"
    "                instruction_mapping.insert(pos - code_address_offset, loc);\n"
    "            }",
)
before = "        debug_assert!(ctx.controls.is_empty());"
assert source.count(before) == 1
source = source.replace(
    before,
    before + "\n        for (_, sequence) in func.builder.arena.iter_mut() {\n"
    "            sequence.instrs.shrink_to_fit();\n"
    "        }",
)
parser.write_text(source)

if sys.argv[1:] == ["--cli"]:
    cli_source = next(sources.glob("*/wasm-bindgen-cli-0.2.129"))
    cli = probe / "cli"
    copytree(cli_source, cli, dirs_exist_ok=True)
    manifest = cli / "Cargo.toml"
    contents = manifest.read_text()
    assert "[patch.crates-io]" not in contents
    manifest.write_text(contents + '\n[workspace]\n\n[patch.crates-io]\nwalrus = { path = "../walrus" }\n')
    sys.exit(0)

(probe / "Cargo.toml").write_text("""
[package]
name = "puzzle-bindgen-memory-probe"
version = "0.1.0"
edition = "2021"

[workspace]

[dependencies]
wasm-bindgen-cli-support = "=0.2.129"

[patch.crates-io]
walrus = { path = "walrus" }
""".lstrip())
(probe / "src").mkdir(exist_ok=True)
(probe / "src/main.rs").write_text("""
use std::{env, path::PathBuf};
use wasm_bindgen_cli_support::Bindgen;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    assert_eq!(args.len(), 2);
    eprintln!("Generating browser bindings");
    let mut output = Bindgen::new()
        .input_path(&args[0])
        .out_name("semio_puzzle")
        .web(true)?
        .omit_default_module_path(false)
        .typescript(true)
        .demangle(false)
        .remove_name_section(true)
        .remove_producers_section(true)
        .generate_output()?;
    eprintln!("Emitting browser bindings");
    output.emit(&args[1])?;
    eprintln!("Finished browser bindings");
    Ok(())
}
""".lstrip())

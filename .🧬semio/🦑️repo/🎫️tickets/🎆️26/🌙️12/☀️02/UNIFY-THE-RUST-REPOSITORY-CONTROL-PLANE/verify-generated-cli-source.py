"""🔬 Run the pinned compiler on the independent generated-input fixture."""
import os
from pathlib import Path
import subprocess
import tempfile

root = Path(__file__).resolve().parent / '🗑️generated'
fixture = root / 'gc-proof'
fixture.mkdir(exist_ok=True)
(fixture / 'Cargo.toml').write_text('''[workspace]
[package]
name = "generated-origin"
version = "0.1.0"
edition = "2021"
[[bin]]
name = "generated-origin"
path = "main.rs"
''', encoding='utf-8')
(fixture / 'build.rs').write_text('''fn main() {
    let output = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap());
    std::fs::write(output.join("build-verbs.rs"), "const BUILD_VERBS: &[&str] = &[\\"run\\", \\"test\\"];\\n").unwrap();
}
''', encoding='utf-8')
(fixture / 'main.rs').write_text('''include!(concat!(env!("OUT_DIR"), "/build-verbs.rs"));
fn main() { println!("{}", BUILD_VERBS.join(",")); }
''', encoding='utf-8')
cargo = Path(os.environ['SEMIO_CROSS_CARGO'])
rustc = cargo.with_name('rustc.exe' if os.name == 'nt' else 'rustc')
compiler_env = dict(os.environ, RUSTC=str(rustc), CARGO_HOME=str(fixture / 'cargo-home'),
                    CARGO_BUILD_JOBS='1', CARGO_INCREMENTAL='0')
with (root / 'generated-cli-physical-cargo.jsonl').open('wb') as stdout:
    subprocess.run([cargo, 'build', '--manifest-path', fixture / 'Cargo.toml', '--offline',
                    '--target-dir', fixture / 'out', '-Zchecksum-freshness', '--message-format=json'],
                   cwd=tempfile.gettempdir(), env=compiler_env, stdout=stdout, check=True)
program = fixture / 'out' / 'debug' / ('generated-origin.exe' if os.name == 'nt' else 'generated-origin')
assert subprocess.check_output([program], cwd=fixture, text=True).strip() == 'run,test'

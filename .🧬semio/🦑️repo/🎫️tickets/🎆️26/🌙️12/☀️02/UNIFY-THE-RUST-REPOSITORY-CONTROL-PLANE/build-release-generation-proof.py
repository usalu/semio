"""📦 Build the production generation owner and isolated publication test drivers."""
import argparse
import json
import os
from pathlib import Path
import subprocess


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("rustc", type=Path)
    parser.add_argument("deps", type=Path)
    args = parser.parse_args()
    ticket = Path(__file__).resolve().parent
    checkout = next(path for path in ticket.parents if (path / "Cargo.toml").is_file())
    out = ticket / "🗑️generated"
    out.mkdir(exist_ok=True)
    owner = checkout / "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client/🔌️mcp/📥️installation/🧬️generation/🦀️.rs"
    driver = out / "release-generation-driver.rs"
    mount = f'''#![cfg_attr(windows, feature(windows_by_handle))]
#[path={json.dumps(str(owner), ensure_ascii=False)}]
mod installation;
'''
    driver.write_text(mount + '''
fn main() {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if let Some(result) = installation::publish_invocation(&args) {
        if let Err(error) = result {
            eprintln!("{error}");
            std::process::exit(2);
        }
        return;
    }
    match installation::dispatch_installed() {
        Ok(Some(path)) => println!("{}", path.display()),
        Ok(None) => println!("{}", env!("SEMIO_RELEASE_PROBE_KIND")),
        Err(error) => {
            eprintln!("{error}");
            std::process::exit(2);
        }
    }
}
''', encoding="utf-8")
    deps = args.deps.resolve()
    flags = [args.rustc, "--edition=2021", "-Awarnings", "-L", f"dependency={deps}"]
    for name in ("serde_json", "semio_framework_hash", "semio_framework_schema_validator"):
        library = max(deps.glob(f"lib{name}-*.rlib"), key=lambda path: path.stat().st_mtime_ns)
        flags.extend(["--extern", f"{name}={library}"])
    suffix = ".exe" if os.name == "nt" else ""
    for label in ("prototype", "release"):
        env = dict(os.environ, SEMIO_RELEASE_PROBE_KIND=label)
        subprocess.run([*flags, driver, "-o", out / f"custody-{label}{suffix}"], check=True, env=env)
    unit = out / "release-generation-tests.rs"
    unit.write_text(mount, encoding="utf-8")
    subprocess.run([*flags, "--test", unit, "-o", out / f"release-generation-tests{suffix}"], check=True)


if __name__ == "__main__":
    main()

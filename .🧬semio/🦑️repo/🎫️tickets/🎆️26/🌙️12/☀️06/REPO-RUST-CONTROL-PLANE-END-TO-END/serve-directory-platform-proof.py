from pathlib import Path
import json
import subprocess

source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🛰️serve/🥾️supervisor/📓️journal/🔐️directory/🦀️.rs").resolve(strict=True)
ticket = Path(__file__).resolve().parent
code = f"""
#![allow(dead_code)]
mod supervisor {{
mod journal {{
#[path={json.dumps(str(source), ensure_ascii=False)}]
mod directory;
pub fn qualify(path: &std::path::Path) -> std::io::Result<()> {{
 let root=directory::Directory::open(path)?;
 let child=root.create("child")?;
 let _file=child.file("stage")?;
 child.publish("stage","custody.json",false)?;
 child.remove("custody.json")?;
 child.sync()
}}
}}
}}
"""
for target in ["aarch64-unknown-linux-musl", "x86_64-pc-windows-gnullvm"]:
    output = ticket / "🗑️generated" / (target+".rmeta")
    try:
        subprocess.run(["repo","tools","exec","--light","rustc","--","--crate-type=lib","--crate-name=serve_generation","--edition=2021","--target",target,"--emit=metadata","-o",str(output),"-"],input=code,text=True,check=True)
        print(f"Compiled exact serve generation custody for {target}.",flush=True)
    finally:
        output.unlink(missing_ok=True)

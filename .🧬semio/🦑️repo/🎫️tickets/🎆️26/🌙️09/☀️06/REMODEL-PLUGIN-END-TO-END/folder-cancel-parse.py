import pathlib,subprocess
root=pathlib.Path.cwd()
rustc='/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
paths=[
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🚪️lifetime/📥️folder-load.rs',
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/🧰️ops/🎞️raw-media/📥️folder-load.rs',
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔌️app/🦀️.rs',
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs',
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🧱️construction/📦️original/🦀️.rs',
'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs',
]
for name in paths:
    subprocess.run([rustc,'--edition=2021','-Zunpretty=ast-tree','-'],input=(root/name).read_text(),text=True,stdout=subprocess.DEVNULL,check=True,timeout=12)
print('six edited Rust source texts parsed; no crate typecheck performed')

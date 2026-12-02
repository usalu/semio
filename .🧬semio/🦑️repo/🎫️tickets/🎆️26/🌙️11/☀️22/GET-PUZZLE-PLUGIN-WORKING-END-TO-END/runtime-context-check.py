#!/usr/bin/env python3
"""🔬 Compile the current Job context against its previously resolved native libraries."""
import json, os, subprocess
from pathlib import Path
root=Path.cwd()
ticket=Path(__file__).resolve().parent
build=ticket/'🗑️generated/native-2d-dec02/b/debug/build'
index={}
for entry in build.glob('*/*/fingerprint/lib-*'):
    if entry.suffix=='.json' or entry.stat().st_size!=16:
        continue
    try: signature=int.from_bytes(bytes.fromhex(entry.read_text()),'little')
    except ValueError: continue
    index.setdefault(signature,[]).append(entry)
fingerprint=build/'semio-framework-job-context-step/938d5fc3719d8498/fingerprint/lib-semio_framework_job_context_step.json'
data=json.loads(fingerprint.read_text())
manifest=root/'🧰️framework/🔨️modules/🧵️job/⏱️context/🧱️step/📦️packages/🦀️rust/Cargo.toml'
rustc=root/'.cache/b/t/m/r/699c2d5d27a9c904/toolchains/nightly-2026-07-20-x86_64-unknown-linux-gnu/bin/rustc'
command=[str(rustc),'--crate-name','semio_framework_job_context_step','--edition=2021','--crate-type=rlib','--emit=metadata','-Z','unstable-options','-Z','threads=1','-C','symbol-mangling-version=hashed',str(manifest.parent/'🦀️.rs'),'-o',str(ticket/'🗑️generated/runtime-context.rmeta')]
for directory in sorted({p.parent for ext in ('rlib','so','dylib','dll') for p in build.glob(f'*/*/out/lib*.{ext}')}):command.extend(('-L',f'dependency={directory}'))
for feature in json.loads(data['features']):command.extend(('--cfg',f'feature="{feature}"'))
for _,name,_,signature in data['deps']:
    if name=='build_script_build':continue
    candidates=index.get(signature,[]);matches=[p for p in candidates if p.name==f'lib-{name}'];entry=matches[0] if len(matches)==1 else candidates[0] if len(candidates)==1 else None
    if entry is None:raise ValueError(f'{name}: {len(candidates)} matching dependencies')
    directory=entry.parent.parent/'out';variant=entry.parent.parent.name;artifact=entry.name.removeprefix('lib-')
    library=next((directory/f'lib{artifact}-{variant}{ext}' for ext in ('.rmeta','.rlib','.so','.dylib','.dll') if (directory/f'lib{artifact}-{variant}{ext}').is_file()),None)
    if library is None:raise FileNotFoundError(name)
    command.extend(('--extern',f'{name}={library}'))
env=dict(os.environ,CARGO_MANIFEST_DIR=str(manifest.parent),CARGO_MANIFEST_PATH=str(manifest),CARGO_PKG_NAME='semio-framework-job-context',CARGO_PKG_VERSION='0.1.0',RUST_MIN_STACK='134217728')
raise SystemExit(subprocess.run(command,env=env).returncode)

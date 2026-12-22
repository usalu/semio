from pathlib import Path
import base64,json,subprocess,sys
ticket=Path(__file__).resolve().parent
root=next(parent for parent in ticket.parents if (parent/'Cargo.toml').exists())
out=ticket/'🗑️generated'
paths=subprocess.check_output(['rg','--files','🧰️framework'],cwd=root,text=True).splitlines()
def source(path):
    return json.dumps(str(root/next(x for x in paths if path in x)),ensure_ascii=False)
url='data:model/gltf-binary;base64,'+base64.b64encode((out/'occlusion'/'large.glb').read_bytes()).decode()
(out/'icon-inline-input.json').write_text(json.dumps({'assetUrl':url,'drawing':{'hiddenLines':True}}))
(out/'icon-inline-url.txt').write_text(url)
harness=out/'icon-inline-source-isolation.rs'
text=(ticket/'icon-inline-source-isolation.rs.in').read_text()
harness.write_text(text.replace('ASSET_SOURCE',source('🎬️scene/📦️asset-source/🦀️.rs')).replace('RETAINED_SOURCE',source('📡️asset-io/📦️retained-source/🦀️.rs')).replace("SVG_PANE",source("🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render/🖼️svg-pane/🦀️.rs")))
cache=root/'.cache/b/r/m/u/l/p983de/prototype/build'
links=[f'-Ldependency={path}' for unit in ['serde','serde_core','serde_derive','serde_json','memchr','itoa','zmij','unicode_ident','proc_macro2','quote','syn'] for path in (cache/unit).glob('*/out')]
for name,unit in [('serde','22a24d788d6ee099'),('serde_json','d779ce0a7baf677f')]:
    links.extend(f'--extern={name}={cache/name/unit/"out"/f"lib{name}-{unit}.{ext}"}' for ext in ['rmeta','rlib'])
binary=out/'icon-inline-source-isolation-tests'
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
for cmd in [[rustc,'--edition=2021','--test',harness,*links,'-o',binary],[binary]]:
    result=subprocess.run(cmd,cwd=root)
    if result.returncode:
        sys.exit(result.returncode)

from pathlib import Path
import subprocess,sys

root=Path(__file__).resolve().parent/'🗑️generated'
build=root/'wasm-build/wasm32-wasip2/debug/build'
libs=root/'guest-libraries'
libs.mkdir(exist_ok=True)
for path in [*build.glob('*/*/out/*.rlib'),*build.glob('*/*/out/*.rmeta')]:
    link=libs/path.name
    if not link.is_symlink():
        link.symlink_to(path)
args=['rustc','--crate-name','semio_hub_note_component','--edition=2021','🌎️hub/🧩️compositions/🗒️note/🧩️component/🦀️.rs','--target','wasm32-wasip2','--crate-type=cdylib','-Copt-level=s','-Ccodegen-units=16','-Cdebuginfo=0','-Zthreads=1','-Zshare-generics=yes','-Clink-arg=--max-memory=536870912','-Clink-arg=-zstack-size=8388608','-Clink-arg=--threads=1','-Ldependency='+str(libs),'--out-dir',str(root)]
for name in ['semio_hub_note','semio_plugin','pack']:
    path=max(libs.glob('lib'+name+'-*.rlib'),key=lambda p:p.stat().st_mtime)
    args+=['--extern',name+'='+str(path)]
if '--link' not in sys.argv:
    args+=['--emit=metadata']
sys.exit(subprocess.call(args))

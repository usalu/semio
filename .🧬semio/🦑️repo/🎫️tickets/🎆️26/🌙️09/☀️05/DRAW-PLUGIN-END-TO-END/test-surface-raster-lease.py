from pathlib import Path
import subprocess,sys
ticket=Path(__file__).parent; lane=ticket/'🗑️generated/n1/debug/build/a'; out=ticket/'🗑️generated/n1-draw'; pixels=out/'libsemio_framework_pixels.rlib'; serde=next(lane.glob('f02f1cc8e28e2438/out/libserde_json-*.rlib'));rustc=subprocess.check_output(['rustup','which','--toolchain','nightly-2026-07-20','rustc'],text=True).strip(); binary=out/'surface-raster-lease-fixture'; fixture=Path('/Users/ueli/.lv/o/3f08/st-agent-494290/🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🗂️layers/🧪️tests/🧫️fixtures/🔣️.json')
args=[rustc,'--edition=2021',str(ticket/'surface-raster-lease-fixture.rs'),'-o',str(binary),'--extern','semio_framework_pixels='+str(pixels),'--extern','serde_json='+str(serde.with_suffix('.rmeta')),'--extern','serde_json='+str(serde),'-L','dependency='+str(out)]
for d in lane.glob('*/out'):args+=['-L','dependency='+str(d)]
r=subprocess.run(args)
if r.returncode:sys.exit(r.returncode)
sys.exit(subprocess.call([str(binary),str(fixture)]))

from pathlib import Path
import subprocess
ticket=Path("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END")
out=ticket/'🗑️generated'
out.mkdir(exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
cache=root=Path("/Users/ueli/Documents/semio")/'.cache/b/r/m/u/l/p983de/prototype/build'
search=[p for p in cache.glob('*/*/out') if p.is_dir()]
unit=cache/'semio-framework-value/ab0091d135dee6ee/out'
libs=[a for suffix in ('rmeta','rlib') for a in ('--extern','semio_framework_value='+str(unit/('libsemio_framework_value-ab0091d135dee6ee.'+suffix)))]
subprocess.run([str(rustc),'--edition=2021',*[a for p in search for a in ('-L','dependency='+str(p))],*libs,str(ticket/'brep-glb-cursor-harness.rs'),'-o',str(out/'brep-glb-cursor')],check=True,timeout=60)
subprocess.run([str(out/'brep-glb-cursor'),str(out)],check=True,timeout=30)

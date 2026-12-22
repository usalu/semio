from pathlib import Path
import subprocess
root=Path("/Users/ueli/Documents/semio")
ticket=Path("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️16/SHOOTING-PLUGIN-END-TO-END")
cache=root/'.cache/b/r/m/u/l/p983de/prototype/build'
out=ticket/'🗑️generated'
out.mkdir(exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
search=[p for p in cache.glob('*/*/out') if p.is_dir()]
common=[str(rustc),'--edition=2021','--crate-type=lib',*[a for p in search for a in ('-L','dependency='+str(p))]]
unit=cache/'semio-framework-value/ab0091d135dee6ee/out'
libs=[a for suffix in ('rmeta','rlib') for a in ('--extern','semio_framework_value='+str(unit/('libsemio_framework_value-ab0091d135dee6ee.'+suffix)))]
subprocess.run([*common,*libs,str(ticket/'brep-producer-type-harness.rs'),'-o',str(out/'libbrep_producer_type_harness.rlib')],check=True,timeout=60)

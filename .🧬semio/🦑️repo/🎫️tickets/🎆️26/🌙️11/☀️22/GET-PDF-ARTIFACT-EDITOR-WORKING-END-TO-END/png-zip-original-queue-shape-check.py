from pathlib import Path
import subprocess,tempfile
root=Path(__file__).parent
shim=(root/'png-zip-original-queue-shape.rs').read_text()
zipper=(root/'stored-zip-stream.rs').read_text()
bridge=(root/'png-zip-original-queue.rs').read_text().replace('#[derive(Default,semio_plugin::__value::RetireOwned)]','#[derive(Default)]').replace('#[derive(semio_plugin::__value::RetireOwned)]','')
bridge='\n'.join(line for line in bridge.splitlines() if not line.startswith('//!'))
with tempfile.TemporaryDirectory(prefix='queue-shape-',dir=root/'🗑️generated') as d:
 p=Path(d);src=p/'shape.rs';src.write_text(shim+'\n'+zipper+'\n'+bridge)
 cmd=['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings','--crate-type=lib','--emit=metadata',str(src)]
 subprocess.run(cmd+['-o',str(p/'native.rmeta')],check=True)
 subprocess.run(cmd+['--target','wasm32-wasip2','-o',str(p/'wasm.rmeta')],check=True)
print('shape only: native and wasm metadata compiled with unimplemented framework stubs; no source authority or receipts exercised')

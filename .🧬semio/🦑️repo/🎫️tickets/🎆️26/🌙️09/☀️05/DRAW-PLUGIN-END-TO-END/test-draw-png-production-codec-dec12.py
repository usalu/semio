"""🧪️ Link a codec witness to the coherent native graph and a foreign PNG decoder."""
from pathlib import Path
import base64
import os
import subprocess

ticket=Path(__file__).resolve().parent
out=ticket/'🗑️generated'/'png-coherent'
seed=0x512374cb
data=bytearray()
for _ in range(8193):
    seed=(seed*1664525+1013904223)&0xffffffff
    data.append(seed>>24)
expected=out/'uri.oracle'
expected.write_bytes(b'data:image/png;base64,'+base64.b64encode(data))
source=(ticket/os.environ.get('DRAW_PNG_TEST_SOURCE','test-draw-png-production-codec-dec12.rs')).read_text().replace('NATIVE_PNG_URI_ORACLE',str(expected.resolve()))
rust=Path('.cache/b/t/m/r/9171f2f44c79a380/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
probe=out/'codec-proof'
scratch=Path(os.environ.get('DRAW_PNG_TEST_SCRATCH',str(out.resolve())))
subprocess.run([str(rust),'--edition=2024','--test','-A','warnings','-Cdebuginfo=0',
    '-o',str(probe),'@'+str(out/'integration-deps.rsp'),'-'],
    input=source,text=True,check=True,env={**os.environ,'TMPDIR':str(scratch)})
subprocess.run([str(probe),'--nocapture','--test-threads=1'],check=True)

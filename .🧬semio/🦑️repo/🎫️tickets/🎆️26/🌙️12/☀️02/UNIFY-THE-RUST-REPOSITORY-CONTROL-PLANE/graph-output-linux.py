"""🐧 Run the exact cross-built CLI and an independent pipe oracle on a Linux kernel."""
import gzip
import hashlib
import json
import subprocess
from pathlib import Path

ticket = Path(__file__).resolve().parent
generated = ticket / '🗑️generated'
guest = generated / 'linux-guest'
workspace = next(p for p in ticket.parents if (p/'Cargo.toml').is_file())
module = next(workspace.glob('🧰*/🛍*/🦑*/🔨*/📚*/🏗*/🕸*/🔍*'))
policy = json.loads(next(module.glob('📡*/🔣️.json')).read_bytes())['definitions']
ports = {name: {k:v for k,v in policy[key]['const'].items() if k in ('argument','ready')}
         for name,key in [('stream','Stream'),('finite','Worker')]}
work = generated / 'graph-egress-guest'
work.mkdir(exist_ok=True)
binary = generated/'entry/aarch64-unknown-linux-musl/debug/repo'
data = binary.read_bytes()
assert data[:4] == b'\x7fELF' and int.from_bytes(data[18:20],'little') == 183
digest = hashlib.sha256(data).hexdigest()
probe = b"""#!/bin/sh
set -eu
trap '/bin/busybox poweroff -f' EXIT
/bin/busybox mount -t proc proc /proc
/bin/busybox mount -t devtmpfs devtmpfs /dev
/bin/busybox uname -sm
/observe
"""
archive = bytearray()
def add(name,data,mode):
    numbers = (len(archive)+1,mode,0,0,1,0,len(data),0,0,0,0,len(name)+1,0)
    archive.extend(b'070701'+''.join(f'{n:08x}' for n in numbers).encode()+name.encode()+b'\0')
    archive.extend(bytes(-len(archive)%4)); archive.extend(data); archive.extend(bytes(-len(archive)%4))
add('repo',data,0o100755)
add('probe',probe,0o100755)
add('observe',(generated/'graph-output-linux').read_bytes(),0o100755)
add('ports.json',json.dumps(ports).encode(),0o100644)
add('cases.json',next(module.glob('🧪*/output-transport.json')).read_bytes(),0o100644)
add('TRAILER!!!',b'',0)
base = (guest/'initramfs').read_bytes()
initrd = work/'initrd'
initrd.write_bytes(base + bytes(-len(base)%4) + gzip.compress(archive, compresslevel=2, mtime=0))
serial = work/'serial.log';serial.write_bytes(b'')
with (work/'vm.log').open('wb') as log:
    status = subprocess.run([guest/'vfkit','--cpus','2','--memory','512','--kernel',guest/'Image','--initrd',initrd,
         '--kernel-cmdline','console=hvc0 rdinit=/probe panic=-1','--device',f'virtio-serial,logFilePath={serial}','--device','virtio-rng'],cwd=work,stdout=log,stderr=log,timeout=80)
serial_text = serial.read_text(errors='replace')
print(digest,serial_text[-3000:],flush=True)
assert status.returncode==0 and 'SEMIO_LINUX_GRAPH_OUTPUT_PASS' in serial_text and serial_text.count('PASS ')==4

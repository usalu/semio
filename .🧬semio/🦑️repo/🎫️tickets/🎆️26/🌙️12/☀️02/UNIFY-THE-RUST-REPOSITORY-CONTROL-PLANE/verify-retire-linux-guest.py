"""🐧 Run the four shared file-retirement cases on a private ARM64 Linux ramdisk."""
from pathlib import Path
import subprocess,gzip,json
ticket=Path(__file__).resolve().parent
g=ticket/'🗑️generated'
boot=g/'linux-guest'
work=g/'retire/aarch64-unknown-linux-musl'
payload=bytearray()
def entry(name,body,mode):
    encoded=name.encode()+b'\0'
    fields=(len(payload)+1,mode,0,0,1,0,len(body),0,0,0,0,len(encoded),0)
    payload.extend(b'070701'+''.join(f'{v:08x}' for v in fields).encode()+encoded)
    payload.extend(bytes(-len(payload)%4));payload.extend(body);payload.extend(bytes(-len(payload)%4))
root=next(p for p in ticket.parents if (p/'Cargo.toml').is_file())
rows=json.loads((root/'🧰️framework/🔨️modules/📁️filesystem/📝️workspace/🧫️fixtures/owned-retirement.json').read_bytes())
lines=['#!/bin/sh','/bin/busybox mkdir -p /proc /sys /dev','/bin/busybox mount -t proc proc /proc','/bin/busybox mount -t sysfs sys /sys','/bin/busybox mount -t devtmpfs dev /dev','run() {']
for row in rows:
    case=row['case'];assert case.isalpha()
    lines+=['/bin/busybox mkdir /'+case+' || return 1',f'actual=$(/verify /{case} {case}) || return 1',f'[ "$actual" = "{str(row["removed"]).lower()}" ] || return 1']
lines+=['}', 'if run; then echo SEMIO_RETIREMENT_LINUX_PASS; else echo SEMIO_RETIREMENT_LINUX_FAIL; fi','/bin/busybox poweroff -f']
entry('probe',('\n'.join(lines)+'\n').encode(),0o100755)
entry('verify',(work/'verify').read_bytes(),0o100755)
entry('TRAILER!!!',b'',0)
base=(boot/'initramfs').read_bytes();rd=work/'initrd';rd.write_bytes(base+bytes(-len(base)%4)+gzip.compress(payload,compresslevel=2,mtime=0))
serial=work/'serial.log';serial.write_bytes(b'')
with (work/'vm.log').open('wb') as log:
    subprocess.run([boot/'vfkit','--cpus','1','--memory','256','--kernel',boot/'Image','--initrd',rd,'--kernel-cmdline','console=hvc0 rdinit=/probe panic=-1','--device',f'virtio-serial,logFilePath={serial}'],stdout=log,stderr=subprocess.STDOUT,timeout=60,check=True)
assert 'SEMIO_RETIREMENT_LINUX_PASS' in serial.read_text(errors='replace')
print('4 physical Linux retirement outcomes passed')

"""🧪 Generate and independently inspect the three native release fixture executables."""
import base64
import gzip
import hashlib
import json
from pathlib import Path
import subprocess

ticket=Path(__file__).resolve().parent
generated=ticket/"🗑️generated"
out=generated/"native-release-fixtures"
out.mkdir(exist_ok=True)
sysroot=Path(subprocess.check_output(["rustup","which","rustc"],text=True).strip()).parent.parent
host=subprocess.check_output([sysroot/"bin/rustc","-vV"],text=True).split("host: ",1)[1].splitlines()[0]
tools=sysroot/"lib/rustlib"/host/"bin"
targets={
  "darwin":("arm64-apple-macos11",".text\n.globl _start\n_start:\n mov x0, #0\n mov x16, #1\n svc #0x80\n",
            ["-flavor","darwin","-arch","arm64","-platform_version","macos","11.0","11.0","-e","_start","-adhoc_codesign","-no_uuid"]),
  "linux":("x86_64-linux-gnu",".text\n.globl _start\n_start:\n mov $60, %eax\n xor %edi, %edi\n syscall\n",
           ["-flavor","gnu","-m","elf_x86_64","-e","_start","--build-id=none"]),
  "win32":("x86_64-pc-windows-msvc",".text\n.globl start\nstart:\n xor %eax, %eax\n ret\n",
           ["-flavor","link","/entry:start","/subsystem:console","/nodefaultlib","/timestamp:0"]),
}
expected={"darwin":("Mach-O arm64","Executable"),"linux":("elf64-x86-64","Executable"),"win32":("COFF-x86-64","IMAGE_FILE_EXECUTABLE_IMAGE")}
fixtures={}
for platform,(target,assembly,flags) in targets.items():
    text=out/(platform+".s")
    obj=out/(platform+".o")
    binary=out/(platform+(".exe" if platform=="win32" else ""))
    text.write_text(assembly)
    subprocess.run(["clang","-target",target,"-c",text,"-o",obj],check=True)
    output=["/out:"+str(binary)] if platform=="win32" else ["-o",binary]
    subprocess.run([tools/"rust-lld",*flags,*output,obj],check=True)
    report=subprocess.check_output([tools/"llvm-readobj","--file-headers","--sections",binary],text=True)
    assert all(value in report for value in expected[platform]),report
    if platform=="darwin":
        subprocess.run(["/usr/bin/codesign","--verify","--strict",binary],check=True)
        assert subprocess.run([binary]).returncode==0
    (out/(platform+".llvm.txt")).write_text(report)
    body=binary.read_bytes()
    fixtures[platform]={"gzipBase64":base64.b64encode(gzip.compress(body,mtime=0)).decode(),
                        "sha256":hashlib.sha256(body).hexdigest(),"bytes":len(body)}
(out/"fixtures.json").write_text(json.dumps(fixtures,indent=2)+"\n")
print({name:{k:v for k,v in row.items() if k!="gzipBase64"} for name,row in fixtures.items()})

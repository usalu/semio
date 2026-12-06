"""🪟 Link the production process meter directly against the Windows system libraries."""
import hashlib,json,os,shutil,subprocess
from pathlib import Path
t=Path(__file__).resolve().parent;g=t/'🗑️generated'
root=next(p for p in t.parents if (p/'Cargo.toml').exists())
src=next((root/'🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity').rglob('footprint.rs'))
stamp=hashlib.sha256(src.read_bytes()).hexdigest()
program=g/'art/forest-windows-link.rs';exe=program.with_suffix('.exe')
program.write_text('#[path = '+json.dumps(str(src),ensure_ascii=False)+'] mod footprint;\nfn main(){let p=std::process::id(); println!("{:?}",footprint::trees(&[p],&||false));}\n')
llvm=g/'windows-link/llvm-mingw-20261202-ucrt-macos-universal/bin'
rustc=shutil.which('rustc')
subprocess.run([rustc,'--crate-name','forest_windows','--edition=2021','--target','x86_64-pc-windows-gnullvm','-C','linker='+str(llvm/'x86_64-w64-mingw32-clang'),'-C','strip=symbols',str(program),'-o',str(exe)],check=True)
imports=subprocess.check_output([llvm/'llvm-readobj','--coff-imports',exe],text=True)
symbols=['GetProcessTimes','K32GetProcessMemoryInfo','CreateToolhelp32Snapshot','GetSystemTimePreciseAsFileTime']
assert all(s in imports for s in symbols) and hashlib.sha256(src.read_bytes()).hexdigest()==stamp
receipt={'target':'x86_64-pc-windows-gnullvm','source':stamp,'binary':hashlib.sha256(exe.read_bytes()).hexdigest(),'imports':symbols,'executed':False}
(g/'routes/forest-windows-link.json').write_text(json.dumps(receipt,indent=2));print(receipt)

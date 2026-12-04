from pathlib import Path
import subprocess
root=Path(__file__).resolve().parents[7]
ticket=Path(__file__).resolve().parent
p=root/'🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs'
s=p.read_text(encoding="utf-8")
def section(start,end):
 i=s.index(start)
 return s[i:s.index(end,i)]
busy=section('fn pipe_busy(', '\n}\n')+'\n}'
transient=section('fn transient_admission(', '\n}\n')+'\n}'
retry=section('fn admit_with_retries<', '\n}\n')+'\n}'
test=section('    fn retries_saturated_pipe_admission_with_a_finite_budget()', '\n    }\n')+'\n    }'
g=next(x for x in ticket.iterdir() if x.name.endswith('generated'))
rs=g/'broker-pipe-retry-witness.rs'
exe=g/'broker-pipe-retry-witness.exe'
rs.write_text('use std::time::Duration;\n'+busy+'\n'+transient+'\n'+retry+'\n#[test]\n'+test+'\n',encoding='utf-8')
subprocess.run(['repo','tools','exec','--light','rustup','--','run','nightly-2026-07-20','rustc','--edition=2021','--test',str(rs),'-o',str(exe)],cwd=root,check=True)
raise SystemExit(subprocess.run([str(exe),'--nocapture'],cwd=root).returncode)

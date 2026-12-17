from pathlib import Path
import subprocess,random,struct,hashlib
t=Path(__file__).parent.resolve()
candidate=t/"occupied-numeric-lexeme.rs"
out=t/"🗑️generated/occupied-numeric"
out.mkdir(parents=True,exist_ok=True)
h=(t/"occupied-numeric-harness.rs").read_text().replace("__CANDIDATE__",str(candidate))
(out/"fixture.rs").write_text(h)
rustc=next((Path.home()/".rustup/toolchains").glob("nightly*"))/"bin"/"rustc"
subprocess.run([str(rustc),"--edition=2021",str(out/"fixture.rs"),"-o",str(out/"fixture")],check=True)
cases=["", " ","+","-0","+0001","  42  ","\u2003-17\u00a0","9007199254740992","9007199254740993","1.0","1e3","NaN","-inf","1 2","0"*384,"0"*385]
r=random.Random(137)
for _ in range(500):
 n=r.randrange(-9007199254740992,9007199254740993)
 cases.append(("  " if r.randrange(2) else "")+str(n)+(" " if r.randrange(2) else ""))
run=subprocess.run([str(out/"fixture")],input="".join(x.encode().hex()+"\n" for x in cases),text=True,capture_output=True,check=True)
lines=run.stdout.splitlines();assert len(lines)==len(cases)
counts={}
for text,line in zip(cases,lines):
 kind,bits,turns=line.split();counts[kind]=counts.get(kind,0)+1
 if kind=="N":assert int(bits,16)==int.from_bytes(struct.pack(">d",float(text)), "big"),text
 if kind=="E":assert text==""
 if len(text.encode())<=384 and kind!="E":assert int(turns)<=max(1,len(text))
for index in [8,9,10,11,12,13,15]:assert lines[index].startswith("U "),cases[index]
print("Rust actual subset vs Rust parser and Python binary64",counts,"max turns",max(int(x.split()[2]) for x in lines))
print("candidate sha256",hashlib.sha256(candidate.read_bytes()).hexdigest())

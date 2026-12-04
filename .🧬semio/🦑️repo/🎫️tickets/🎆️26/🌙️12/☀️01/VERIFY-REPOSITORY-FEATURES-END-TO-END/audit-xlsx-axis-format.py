"""🧪 Compare real bounded whole-axis formatter to the cold shared translator."""
from pathlib import Path
import subprocess,shutil,tempfile
T=Path(__file__).parent
r=Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx")
s=next(r.rglob("🧮️reference-work/shared-reference.rs")).read_text();axis=s[s.index("#[derive(Default)]\nstruct AxisRange"):s.index("/// 🚦 Streamed bytes")]
cold=next(r.rglob("🧮️calculation/📋️shared-formula/🦀️.rs")).read_text();cold=cold[cold.index("/// 🧭️ The master"):]
helpers=r"""const XLSX_MAX_COLUMN:u32=16383;const XLSX_MAX_ROW:u32=1048576;fn column_index(s:&str)->Option<u32>{let mut n=0u32;for c in s.bytes(){if !c.is_ascii_alphabetic(){return None}n=n.checked_mul(26)?.checked_add(u32::from(c.to_ascii_uppercase()-b'A'+1))?}n.checked_sub(1)}fn column_letter(mut n:u32)->String{let mut b=Vec::new();n+=1;while n>0{n-=1;b.push((b'A'+(n%26) as u8) as char);n/=26}b.iter().rev().collect()}"""
fixture=r"""
fn main(){for (source,kind,left,right,a,b,delta) in [("$2:4",1,2,4,true,false,-1),("1:2",1,1,2,false,false,-1),("1048575:1048576",1,1048575,1048576,false,false,1),("$D:F",2,4,6,true,false,-2),("B:C",2,2,3,false,false,-2),("$XFD:XFD",2,16384,16384,true,false,-2)]{let mut axis=AxisRange{kind,left,value:right,count:1,left_absolute:a,right_absolute:b,..Default::default()};axis.finish(delta);let mut out=Vec::new();while axis.written<axis.total{out.push(axis.byte());axis.written+=1}let expected=if kind==1{translate_formula(source,delta,0)}else{translate_formula(source,0,delta)};assert_eq!(String::from_utf8(out).unwrap(),expected)}}
"""
with tempfile.TemporaryDirectory(prefix="axis-format-",dir=T/"🗑️generated") as d:
 d=Path(d);src=d/"law.rs";exe=d/"law";src.write_text(helpers+cold+axis+fixture);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)

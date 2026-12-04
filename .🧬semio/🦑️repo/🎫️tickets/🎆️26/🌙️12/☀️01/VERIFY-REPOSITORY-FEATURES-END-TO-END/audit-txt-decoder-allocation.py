from pathlib import Path
import subprocess, tempfile, shutil, json
source=next(Path("✏️s").rglob("🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/✏️editor/📥️natural/🦀️.rs")).read_text()
core=source[source.index("#[derive(Clone, Copy, PartialEq, Eq)]"):source.index("impl NaturalFileDecodeCursor<TxtSnapshot> for Decoder")]
core=core.replace("MediaError::Payload(NATURAL_FILE_PORT.into(), message.into())","message.into()")
stubs=r"""
extern crate self as semio_framework_job;
struct OriginalTurnFailure;
const STDIO_TXT_DOCUMENT_SCHEMA:&str="s.stdio.txt";
type MediaError = String;
#[derive(Clone,Copy)] struct ToolExecutionContract {max_decoded_items:usize}
#[derive(Default)] struct NaturalFileDecodeProgress;
trait ErasedSnapshotRetirement {}
struct NaturalFilePagedSource;struct Bytes;
impl NaturalFilePagedSource {fn original(&self)->Option<&Bytes>{None}}
impl Bytes {fn read_bytes(&self,_:usize,_:&mut [u8])->usize{0}}
#[derive(Default)] enum LineEnding{#[default] Lf,CrLf}
#[derive(Default)] struct TxtSnapshot{schema:String,lines:Vec<String>,trailing_newline:bool,line_ending:LineEnding}
struct PaidBacking<T>(std::marker::PhantomData<T>);
impl<T> Default for PaidBacking<T>{fn default()->Self{Self(std::marker::PhantomData)}}
"""
inputs=["", "hello", "\n", "a\n\nb\n", "a\r\nb\r\n", "é🙂\r\nline\ninside", "α"*1000]
cases=[]
for x in inputs:
 sep="\r\n" if "\r\n" in x else "\n"; trailing=x.endswith(sep); content=x[:-len(sep)] if trailing else x; lines=content.split(sep) if x else []
 quote=lambda v:json.dumps(v,ensure_ascii=False)
 cases.append("check("+quote(x)+", &["+",".join(quote(v) for v in lines)+"], "+str(trailing).lower()+", "+str(sep=="\r\n").lower()+");")
main=r"""
fn check(input:&str, expected:&[&str],trailing:bool,crlf:bool){for limit in 1..=7{let mut d=Decoder::new(ToolExecutionContract{max_decoded_items:10000},Some(input.as_bytes().to_vec()),None,input.len());let result=loop{match d.phase{Phase::AllocateSchema=>{assert!(d.line.is_none());d.line=Some(Vec::with_capacity(STDIO_TXT_DOCUMENT_SCHEMA.len()));d.phase=Phase::SchemaBytes},Phase::AllocateLines=>{assert_eq!(d.snapshot.as_ref().unwrap().lines.capacity(),0);d.snapshot.as_mut().unwrap().lines=Vec::with_capacity(d.line_count);d.phase=Phase::Discover},Phase::AllocateLine=>{assert!(d.line.is_none());d.line=Some(Vec::with_capacity(d.line_end-d.line_start));d.position=d.line_start;d.phase=Phase::Lines},_=>{}}if let Some(done)=d.step(limit).unwrap().1{break done}};assert_eq!(result.lines,expected);assert_eq!(result.trailing_newline,trailing);assert_eq!(matches!(result.line_ending,LineEnding::CrLf),crlf)}}
fn main(){CASES println!("actual TXT parser: allocation stops and Python oracle cases passed");}
""".replace("CASES", "".join(cases))
ticket=next(Path(".🧬semio").rglob("txt-original-decoder-current-audit.md")).parent
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"case.rs";p.write_text(stubs+core+main);subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(p),"-o",str(Path(d)/"case")],check=True);subprocess.run([str(Path(d)/"case")],check=True)

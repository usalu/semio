"""🧪 Compare real TXT splice planning against Python Unicode scalar edits."""
from itertools import product
from pathlib import Path
import shutil, subprocess, tempfile

root = Path(__file__).parent
source = next(Path("✏️s").rglob("🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🧬️mutations/✂️splice-text/🦀️.rs")).read_text()
support = next(Path("✏️s").rglob("🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧬️schema/🔨️modules/🧬️mutation-support/🦀️.rs")).read_text()
source = source[source.index("struct Window {"):source.index("impl protocol::MutationKind")]
support = support[support.index("pub fn non_canonical_shape"):support.index("//#endregion 🔖️Carrier")]
stub = r"""
#[derive(Clone,Copy,PartialEq,Eq)] enum LineEnding{Lf,CrLf}
impl LineEnding{fn as_str(self)->&'static str{match self{Self::Lf=>"\n",Self::CrLf=>"\r\n"}}}
struct TxtSnapshot{lines:Vec<String>,trailing_newline:bool,line_ending:LineEnding}
impl TxtSnapshot{fn from_body(body:&str)->Self{if body.is_empty(){return Self{lines:vec![],trailing_newline:false,line_ending:LineEnding::Lf}}let line_ending=if body.contains("\r\n"){LineEnding::CrLf}else{LineEnding::Lf};let sep=line_ending.as_str();let trailing_newline=body.ends_with(sep);let c=if trailing_newline{&body[..body.len()-sep.len()]}else{body};Self{lines:c.split(sep).map(str::to_string).collect(),trailing_newline,line_ending}}fn to_body(&self)->String{let mut b=self.lines.join(self.line_ending.as_str());if self.trailing_newline{b.push_str(self.line_ending.as_str())}b}}
#[derive(Default,PartialEq,Debug)] struct TxtDiff{trailing_newline:Option<bool>,line_ending:Option<LineEnding>,lines:Option<TxtLinesDiff>}
#[derive(PartialEq,Debug)] struct TxtLinesDiff{removed:Vec<usize>,modified:Vec<TxtLineModified>,added:Vec<TxtLineAdded>}
#[derive(PartialEq,Debug)] struct TxtLineModified{index:usize,text:String}
#[derive(PartialEq,Debug)] struct TxtLineAdded{index:usize,text:String}
#[derive(Clone,Debug)] struct TextSplice{offset:u32,delete:u32,insert:String}
struct SpliceTextMutation{splices:Vec<TextSplice>}
fn apply(base:&TxtSnapshot,d:TxtDiff)->String{let mut lines=base.lines.clone();if let Some(mut ops)=d.lines{for m in ops.modified{lines[m.index]=m.text}ops.removed.sort_unstable();for i in ops.removed.into_iter().rev(){lines.remove(i);}ops.added.sort_by_key(|a|a.index);for a in ops.added{let i=a.index.min(lines.len());lines.insert(i,a.text);}}TxtSnapshot{lines,trailing_newline:d.trailing_newline.unwrap_or(base.trailing_newline),line_ending:d.line_ending.unwrap_or(base.line_ending)}.to_body()}
fn unhex(s:&str)->String{let b=(0..s.len()).step_by(2).map(|i|u8::from_str_radix(&s[i..i+2],16).unwrap()).collect();String::from_utf8(b).unwrap()}
"""
stub = stub.replace("#[derive(Clone,Copy,PartialEq,Eq)] enum", "#[derive(Clone,Copy,PartialEq,Eq,Debug)] enum")
main = r"""
fn main(){use std::io::{self,BufRead};for row in io::stdin().lock().lines(){let row=row.unwrap();let a:Vec<_>=row.split('\t').collect();let body=unhex(a[0]);let expected=unhex(a[a.len()-1]);let splices=a[1..a.len()-1].chunks_exact(3).map(|p|TextSplice{offset:p[0].parse().unwrap(),delete:p[1].parse().unwrap(),insert:unhex(p[2])}).collect::<Vec<_>>();let offset=splices[0].offset;let delete=splices[0].delete;let snap=TxtSnapshot::from_body(&body);let m=SpliceTextMutation{splices};match m.plan(&snap){Ok(d)=>{let actual=apply(&snap,d);if actual!=expected{println!("MISMATCH {:?} {} {} {:?} {:?} {:?}",body,offset,delete,m.splices[0].insert,expected,actual);return}let undo=SpliceTextMutation{splices:m.undo(&body.chars().collect::<Vec<_>>())};let after=TxtSnapshot::from_body(&actual);match undo.plan(&after){Ok(d)=>{let restored=apply(&after,d);if restored!=body{println!("UNDO {:?} {} {} {:?} {:?}",body,offset,delete,m.splices[0].insert,restored);return}},Err(e)=>{println!("UNDO REFUSAL {:?} {} {} {:?} {}",body,offset,delete,m.splices[0].insert,e);return}}},Err(e)=>{println!("REFUSAL {:?} {} {} {:?} {:?} {}",body,offset,delete,m.splices[0].insert,expected,e);return}}}println!("PASS")}
"""
def hexed(value): return value.encode().hex()
rows = []
for length in range(5):
    for chars in product("a🙂\r\n", repeat=length):
        body = "".join(chars)
        for start in range(len(body)+1):
            for end in range(start,len(body)+1):
                for inserted in ("", "b", "🙂", "\r", "\n", "\r\n", "\n🙂"):
                    expected = body[:start]+inserted+body[end:]
                    rows.append("\t".join((hexed(body),str(start),str(end-start),hexed(inserted),hexed(expected))))
for body, start, end, inserted in (("a\r\nb", 1, 3, ""), ("ab", 1, 1, "\r\n"), ("a\nb\r\nc", 3, 5, "")):
    rows.insert(0,"\t".join((hexed(body),str(start),str(end-start),hexed(inserted),hexed(body[:start]+inserted+body[end:]))))
for length in range(4):
    for chars in product("a🙂\r\n", repeat=length):
        body = "".join(chars)
        for first in range(length + 1):
            for first_end in range(first, length + 1):
                for second in range(first_end, length + 1):
                    for left, right in product(("", "\r", "\n"), repeat=2):
                        expected = body[:first] + left + body[first_end:second] + right + body[second:]
                        rows.append("\t".join((hexed(body), str(first), str(first_end-first), hexed(left), str(second), "0", hexed(right), hexed(expected))))

import json
fixture = next(Path("✏️s").rglob("🔤️txt/🏅️standards/🔖️utf-8/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/✂️splice-text/🔣️.json"))
for case in json.loads(fixture.read_text())["cases"]:
    if case["after"] is None:
        continue
    body = case["before"]
    previous = 0
    expected = ""
    fields = [hexed(body)]
    for splice in case["splices"]:
        offset, delete = splice["offset"], splice["delete"]
        expected += body[previous:offset] + splice["insert"]
        previous = offset + delete
        fields.extend((str(offset), str(delete), hexed(splice["insert"])))
    expected += body[previous:]
    assert expected == case["after"], case["id"]
    fields.append(hexed(expected))
    rows.append("\t".join(fields))
with tempfile.TemporaryDirectory(dir=root / "🗑️generated") as temporary:
    path = Path(temporary)
    code = path / "law.rs"
    code.write_text(stub + support + source + main)
    subprocess.run([shutil.which("rustc"), "--edition=2021", "-A", "warnings", str(code), "-o", str(path / "law")], check=True)
    result = subprocess.run([str(path / "law")], input="\n".join(rows)+"\n", capture_output=True, text=True, check=True)
    print(len(rows), result.stdout.strip())
    assert result.stdout.strip() == "PASS", result.stdout

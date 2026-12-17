"""🎯️ Show why an index-only selection removal cannot survive reordering."""
from pathlib import Path
import subprocess,sys
root=next(p.parent for p in Path(__file__).resolve().parents if p.name==".🧬semio")
f=root/"✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🔺️diff/🗂️keyed-row-sections/🦀️.rs"
s=f.read_text();i=s.index("impl Iso16757SelectionConstraintsRows");i=s.index("    fn strictly_ascending",i);j=s.index("    pub(super) fn inverse_rows",i);body=s[i:j].replace("pub(super) fn apply_rows","fn apply_rows")
code=r'''
extern crate self as semio_s_artifact_norm_iso16757_model;
extern crate self as protocol;
pub mod part_1 { #[derive(Clone)] pub struct SelectionConstraint { pub id:String } }
#[derive(Debug)] pub struct MutationApplyError;
impl MutationApplyError { fn new(_: &str,_: impl Into<String>)->Self {Self} fn at(self,_: impl IntoIterator<Item=String>)->Self {self} }
struct Inserted { index:usize, row:part_1::SelectionConstraint }
struct Iso16757SelectionConstraintsRows { removed:Vec<usize>, inserted:Vec<Inserted> }
impl Iso16757SelectionConstraintsRows {
'''+body+r'''
}
fn main(){
 let current=vec![part_1::SelectionConstraint{id:"b".into()},part_1::SelectionConstraint{id:"a".into()}];
 let stale=Iso16757SelectionConstraintsRows{removed:vec![0],inserted:vec![]};
 let result=stale.apply_rows(&current).unwrap();
 println!("{}",result[0].id);
}
'''
out=Path(__file__).parent/"🗑️generated/selection-stale-removal";out.mkdir(parents=True,exist_ok=True);src=out/"probe.rs";src.write_text(code);bin=out/"probe";subprocess.run([sys.argv[1],"-Awarnings","--edition=2021",str(src),"-o",str(bin)],check=True);actual=subprocess.check_output([bin],text=True).strip();expected="b";assert actual=="a" and actual!=expected;print("stale index removes b, not intended a; expected surviving b, actual surviving a")

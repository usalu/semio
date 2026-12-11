from pathlib import Path
import subprocess
import shutil

root = Path.cwd()
ticket = root / '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️26/NORM-ARTIFACTS-FEATURE-COMPLETE-COMPLIANCE-ASSESSMENTS'
out = ticket / '🗑️generated'
out.mkdir(exist_ok=True)
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/🌍️en1997/🏅️standards/🔖️1/🪆️subsets/✳️any'
leaf = (base / '🧬️schema/🧬️mutations/🏛️change-load-case-precautions/🦀️.rs').read_text()
start = leaf.index('    fn diff(&self, base:')
end = leaf.rfind('\n}')
methods = leaf[start:end]
macro = root / '✏️s/🔌️plugins/📕️norm/⚖️compliance/🩹️row-patch/🦀️.rs'
review = base / '🧬️schema/💡️inferences/⚖️checks/📇️catalogue/🏛️foundations/eccentricity.rs'
source = r'''#![allow(dead_code, unused_variables)]
#[path = "MACRO"] mod real_patch;
#[path = "REVIEW"] mod review;
#[derive(Clone, Debug, Default, PartialEq)] struct Case { id: String, precaution_reference: Option<String>, precaution_assessment: Option<String>, precaution_conclusion: Option<String> }
#[derive(Clone, Debug, Default, PartialEq)] struct Footing { id: String, load_cases: Vec<Case> }
#[derive(Clone, Debug, Default, PartialEq)] struct En1997Snapshot { footings: Vec<Footing> }
#[derive(Clone, Debug, Default, PartialEq)] struct En1997FootingsLoadCasesPatch { precaution_reference: Option<String>, clear_precaution_reference: Option<bool>, precaution_assessment: Option<String>, clear_precaution_assessment: Option<bool>, precaution_conclusion: Option<String>, clear_precaution_conclusion: Option<bool> }
impl En1997FootingsLoadCasesPatch {
 fn apply(&self, row: &mut Case) {
  nested_patch!(@commit self row capability clearable precaution_reference = (clear_precaution_reference));
  nested_patch!(@commit self row capability clearable precaution_assessment = (clear_precaution_assessment));
  nested_patch!(@commit self row capability clearable precaution_conclusion = (clear_precaution_conclusion));
 }
 fn absorb(&mut self, later: Self) {
  nested_patch!(@absorb self later clearable precaution_reference = (clear_precaution_reference));
  nested_patch!(@absorb self later clearable precaution_assessment = (clear_precaution_assessment));
  nested_patch!(@absorb self later clearable precaution_conclusion = (clear_precaution_conclusion));
 }
 fn inverse(&self, row: &Case) -> Self { Self {
  precaution_reference: nested_patch!(@inverse self row clearable precaution_reference = (clear_precaution_reference)),
  clear_precaution_reference: nested_patch!(@inverse self row clear clear_precaution_reference = (precaution_reference)),
  precaution_assessment: nested_patch!(@inverse self row clearable precaution_assessment = (clear_precaution_assessment)),
  clear_precaution_assessment: nested_patch!(@inverse self row clear clear_precaution_assessment = (precaution_assessment)),
  precaution_conclusion: nested_patch!(@inverse self row clearable precaution_conclusion = (clear_precaution_conclusion)),
  clear_precaution_conclusion: nested_patch!(@inverse self row clear clear_precaution_conclusion = (precaution_conclusion)),
 } }
}
#[derive(Clone, Debug, Default, PartialEq)] struct En1997FootingsLoadCasesRows { id: String, patch: En1997FootingsLoadCasesPatch }
impl En1997FootingsLoadCasesRows { fn modification(id: &str, patch: En1997FootingsLoadCasesPatch) -> Self { Self { id: id.into(), patch } } }
#[derive(Clone, Debug, Default, PartialEq)] struct En1997FootingsPatch { load_cases: En1997FootingsLoadCasesRows }
#[derive(Clone, Debug, Default, PartialEq)] struct En1997FootingsRows { id: String, patch: En1997FootingsPatch }
impl En1997FootingsRows { fn modification(id: &str, patch: En1997FootingsPatch) -> Self { Self { id: id.into(), patch } } }
#[derive(Clone, Debug, Default, PartialEq)] struct En1997Diff { footings: Option<En1997FootingsRows> }
mod protocol {
 #[derive(Debug)] pub struct MutationOutcome<T> { pub diff: Option<T>, pub error: bool, pub no_op: bool }
 impl<T> MutationOutcome<T> { pub fn new(v:T)->Self{Self{diff:Some(v),error:false,no_op:false}} pub fn empty()->Self{Self{diff:None,error:false,no_op:false}} pub fn error(_: &str,_:&str,_:Vec<String>)->Self{Self{diff:None,error:true,no_op:false}} pub fn warning(mut self,_:&str,_:&str)->Self{self.no_op=true;self} }
}
mod semio_framework_value { #[derive(Debug)] pub struct ValueError; }
#[derive(Clone, Debug, PartialEq)] struct ChangeLoadCasePrecautions { footing_id: String, id: String, reference: Option<String>, assessment: Option<String>, conclusion: Option<String> }
type Op = ChangeLoadCasePrecautions;
impl ChangeLoadCasePrecautions {
METHODS
}
fn apply(doc:&mut En1997Snapshot, diff:&En1997Diff) { let f=diff.footings.as_ref().unwrap();let row=doc.footings.iter_mut().find(|x|x.id==f.id).unwrap();let l=&f.patch.load_cases;let case=row.load_cases.iter_mut().find(|x|x.id==l.id).unwrap();l.patch.apply(case); }
fn event(reference:Option<&str>,assessment:Option<&str>,conclusion:Option<&str>)->ChangeLoadCasePrecautions { ChangeLoadCasePrecautions{footing_id:"F".into(),id:"A".into(),reference:reference.map(str::to_owned),assessment:assessment.map(str::to_owned),conclusion:conclusion.map(str::to_owned)} }
fn status(row:&Case,e:f64)->review::PrecautionReview {review::precaution_review(e,3.0,row.precaution_reference.as_deref().unwrap_or(""),row.precaution_assessment.as_deref().unwrap_or(""),row.precaution_conclusion.as_deref().unwrap_or(""))}
fn main(){
 let mut doc=En1997Snapshot{footings:vec![Footing{id:"F".into(),load_cases:vec![Case{id:"A".into(),..Default::default()},Case{id:"B".into(),..Default::default()}]}]};let initial=doc.clone();
 assert_eq!(status(&doc.footings[0].load_cases[0],1.0),review::PrecautionReview::NotRequired);
 assert_eq!(status(&doc.footings[0].load_cases[0],-1.01),review::PrecautionReview::Unverified);
 let e1=event(Some("drawing"),None,None);let d1=e1.diff(&doc).diff.unwrap();apply(&mut doc,&d1);assert_eq!(status(&doc.footings[0].load_cases[0],-1.01),review::PrecautionReview::Unverified);
 let e2=event(Some("drawing"),Some("review"),Some("adequate"));let d2=e2.diff(&doc).diff.unwrap();let mid=doc.clone();apply(&mut doc,&d2);assert_eq!(status(&doc.footings[0].load_cases[0],-1.01),review::PrecautionReview::Adequate);assert_eq!(status(&doc.footings[0].load_cases[1],-1.01),review::PrecautionReview::Unverified);
 let inverse=e2.inverse(&mid).unwrap().remove(0);let undo=inverse.diff(&doc).diff.unwrap();apply(&mut doc,&undo);assert_eq!(doc,mid);
 let mut composed=d1.footings.as_ref().unwrap().patch.load_cases.patch.clone();composed.absorb(d2.footings.as_ref().unwrap().patch.load_cases.patch.clone());let mut c=initial.footings[0].load_cases[0].clone();composed.apply(&mut c);assert_eq!(status(&c,-1.01),review::PrecautionReview::Adequate);let back=composed.inverse(&initial.footings[0].load_cases[0]);back.apply(&mut c);assert_eq!(c,initial.footings[0].load_cases[0]);
 let e3=event(Some("drawing"),Some("review"),Some("inadequate"));let d3=e3.diff(&doc).diff.unwrap();apply(&mut doc,&d3);assert_eq!(status(&doc.footings[0].load_cases[0],-1.01),review::PrecautionReview::Inadequate);
 let clear=event(None,Some("review"),Some("inadequate"));let d4=clear.diff(&doc).diff.unwrap();assert_eq!(d4.footings.as_ref().unwrap().patch.load_cases.patch.clear_precaution_reference,Some(true));apply(&mut doc,&d4);assert_eq!(status(&doc.footings[0].load_cases[0],-1.01),review::PrecautionReview::Unverified);assert!(clear.diff(&doc).no_op);let mut missing=clear;missing.id="missing".into();assert!(missing.diff(&doc).error);
 println!("production mutation bodies, clearable patch macro arms and precaution review: set, clear, inverse, composition, threshold and case isolation passed");
}
'''.replace('MACRO', str(macro)).replace('REVIEW', str(review)).replace('METHODS', methods)
try:
    rust = out / 'precaution-witness.rs'
    executable = out / 'precaution-witness'
    rust.write_text(source)
    subprocess.run(['rustc', '--edition=2021', '--crate-name', 'precaution_witness', str(rust), '-o', str(executable)], check=True)
    subprocess.run([str(executable)], check=True)
finally:
    shutil.rmtree(out)

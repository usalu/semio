# 🤖️ Compile the actual automation report and factor bodies against a small report host, then compare the shared rows with SymPy.
from pathlib import Path
import subprocess, sys
import sympy
root = Path.cwd() / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any'
ticket = Path(__file__).parent
gen = ticket / '🗑️generated/din18599-automation'
gen.mkdir(parents=True, exist_ok=True)
def block(path, marker):
    text = (root / path).read_text()
    start = text.index(marker)
    opening = text.index('{', start)
    depth = 1
    for end in range(opening + 1, len(text)):
        depth += (text[end] == '{') - (text[end] == '}')
        if depth == 0:
            return text[start:end + 1]
    raise ValueError(marker)
check = block('🧬️schema/💡️inferences/⚖️checks/🩺️document-evaluation/🤖️automation-and-energy-checks/🦀️.rs', 'pub(super) fn check_automation')
factor = block('🧬️schema/💡️inferences/⚖️checks/🧮️balance-model/🦀️.rs', 'pub fn automation_factor')
table = block('🧬️schema/💡️inferences/⚖️checks/📜️norm-tables/🦀️.rs', 'pub mod din_v_18599_11_automation_factor')
stub = r'''#[derive(Debug,Clone,Copy)] enum AutomationClass{A,B,C,D}
struct Din18599Snapshot{automation_class:AutomationClass}
#[derive(Clone,Copy)] struct AnnexChoice;
struct ClauseId;impl ClauseId{fn new(_:&str,_:&str,_:&str)->Self{Self}}
struct SubjectRef;impl SubjectRef{fn new(_:&str,_:&str,_:CopyText)->Self{Self}}
struct CopyText{en:String,de:String} fn copy(en:&str,de:&str)->CopyText{CopyText{en:en.into(),de:de.into()}}
fn dimensionless(x:f64)->f64{x}
struct CheckResult{status:&'static str,computed:f64,remedies:usize,explanation:CopyText}
struct CheckReport{checks:Vec<CheckResult>} impl CheckReport{fn push(&mut self,c:CheckResult){self.checks.push(c)}}
impl CheckResult{
 fn assess(_:&str,_:&str,_:ClauseId,_:SubjectRef,_:CopyText)->Self{Self{status:"unset",computed:0.,remedies:0,explanation:copy("","")}}
 fn informative(mut self,n:f64)->Self{self.status="Info";self.computed=n;self}
 fn annex(self,_:AnnexChoice)->Self{self}
 fn explanation(mut self,c:CopyText)->Self{self.explanation=c;self}
 fn build(self)->Self{self}
}
TABLE
FACTOR
CHECK
fn main(){for class in [AutomationClass::A,AutomationClass::B,AutomationClass::C,AutomationClass::D]{let mut report=CheckReport{checks:vec![]};check_automation(&Din18599Snapshot{automation_class:class},&mut report,AnnexChoice);let c=&report.checks[0];assert!(c.explanation.en.contains(&format!("{:?}",class)));assert!(!c.explanation.de.is_empty());println!("{:?}\t{:.2}\t{}\t{}",class,c.computed,c.status,c.remedies);}}
'''
(gen/'witness.rs').write_text(stub.replace('TABLE',table).replace('FACTOR',factor).replace('CHECK',check.replace('pub(super) fn', 'fn')))
subprocess.run([sys.argv[1], '--edition=2021', str(gen/'witness.rs'), '-o', str(gen/'witness')], check=True)
actual = subprocess.check_output([str(gen/'witness')], text=True).splitlines()
rows = (root/'🧪️tests/🧫️fixtures/🤖️automation/🔣️.tsv').read_text().splitlines()[1:]
expected = []
for row in rows:
    grade, factor, status = row.split('\t')
    independent = sympy.Rational(factor)
    assert sympy.Rational(0) < independent <= sympy.Rational(1)
    expected.append(f'{grade}\t{float(independent):.2f}\t{status}\t0')
assert actual == expected, (actual, expected)
print('Production report and SymPy fixture agree:', '; '.join(actual))

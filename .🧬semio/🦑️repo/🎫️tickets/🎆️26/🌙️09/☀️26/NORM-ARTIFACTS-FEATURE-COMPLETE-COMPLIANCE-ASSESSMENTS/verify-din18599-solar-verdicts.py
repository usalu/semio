from pathlib import Path
import subprocess
import json
import tempfile

root = Path(__file__).resolve().parents[7]
base = root / '✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any'
eval_dir = base / '🧬️schema/💡️inferences/⚖️checks/🩺️document-evaluation'
main = (eval_dir / '🦀️.rs').read_text()
heat = (eval_dir / '🏠️envelope-and-heating-checks/🦀️.rs').read_text()
cool = (eval_dir / '💡️lighting-water-cooling-checks/🦀️.rs').read_text()
primary = (eval_dir / '🤖️automation-and-energy-checks/🦀️.rs').read_text()
helper = main[main.index('fn missing_transparent_area_basis('):main.index('\n}\n', main.index('fn missing_transparent_area_basis(')) + 2]
def solar_branch(source):
    start = source.index('        if missing_solar {')
    return source[start:source.index('\n        }', start) + len('\n        }')]
def condition(source, prefix):
    start = source.index(prefix)
    return source[start:source.index(' {', start)]
start = primary.index('        if missing_solar || doc.method')
end = primary.index('\n        if !missing_solar && q_p > limit', start)
primary_status = primary[start:end]
assert 'if doc.cooling.is_installed() {' in cool
assert '.not_applicable(copy("No cooling system present."' in cool
assert 'check_transparent_area_basis(doc, &mut report, annex)' in main
trace_dir = base / '🧭️spec-trace'
trace_rust = (trace_dir / '🦀️.rs').read_text()
trace_json = json.loads((trace_dir / '🔣️.json').read_text())
for item in trace_json['items']:
    line = next(line for line in trace_rust.splitlines() if f'SpecTrace::new("{item["id"]}"' in line)
    for value in [item['clause'], item['entity'], *item['realisation'].get('checks', []), item['description']['en'], item['description']['de']]:
        assert json.dumps(value, ensure_ascii=False) in line, (item['id'], value)
assert 'din18599.2.transparent-area-basis' in (base / '🧬️schema/💡️inferences/🧮️units/🦀️.rs').read_text()
rust = r'''
#[derive(Clone,Copy,PartialEq,Debug)] enum CheckStatus { Pass, UnverifiedBasis, NotApplicable }
#[derive(Clone,Copy,PartialEq)] enum BuildingCategory { Residential, NonResidential }
#[derive(Clone,Copy,PartialEq)] enum CalculationMethod { Tabular, Detailed }
#[derive(Clone,Copy,PartialEq)] enum PvGenerationBasis { NoPv, Other }
struct Kind(bool); impl Kind { fn transmits_solar_radiation(&self)->bool { self.0 } }
struct Element { kind: Kind, area_m2: f64 }
struct Zone { fan_schedule: Option<()> }
struct Cooling(bool); impl Cooling { fn is_installed(&self)->bool { self.0 } }
struct Renewables { solar_thermal_kwh_a:f64 }
struct Din18599Snapshot { elements:Vec<Element>, method:CalculationMethod, building_category:BuildingCategory, zones:Vec<Zone>, renewables:Renewables, cooling:Cooling }
struct Derived { pv_generation_basis:PvGenerationBasis }
fn zone_fan_schedule(_: &Zone)->Option<()> {None}
fn residential_dhw_profile_kwh_a(_: &Din18599Snapshot)->Option<f64> {Some(1.0)}
struct Builder { status:CheckStatus }
impl Builder { fn status(mut self,s:CheckStatus)->Self {self.status=s;self} fn explanation(self,_:(String,String))->Self {self} }
fn copy(a:&str,b:&str)->(String,String) {(a.into(),b.into())}
HELPER
fn test(doc:&Din18599Snapshot, q_h:f64,q_h_ref:f64,q_c:f64,q_p:f64,limit:f64) -> [(CheckStatus,bool);3] {
 let missing_solar=missing_transparent_area_basis(doc);
 let mut b=Builder{status:CheckStatus::Pass};
 HEAT_BRANCH
 let mut heat_remedy=false; HEAT_CONDITION { heat_remedy=true; }
 let h=(b.status,heat_remedy);
 let mut b=Builder{status:CheckStatus::Pass};
 let mut cooling_remedy=false;
 if doc.cooling.is_installed() {
 COOL_BRANCH
 COOL_CONDITION { cooling_remedy=true; }
 } else { b=b.status(CheckStatus::NotApplicable); }
 let c=(b.status,cooling_remedy);
 let mut b=Builder{status:CheckStatus::Pass};
 let derived=Derived{pv_generation_basis:PvGenerationBasis::NoPv};
 let unresolved_carrier:Option<()> = None;
 PRIMARY_BRANCH
 PRIMARY_STATUS
 let mut primary_remedy=false; PRIMARY_CONDITION { primary_remedy=true; }
 [h,c,(b.status,primary_remedy)]
}
fn main() {
 let mut doc=Din18599Snapshot{elements:vec![Element{kind:Kind(true),area_m2:2.}],method:CalculationMethod::Detailed,building_category:BuildingCategory::Residential,zones:vec![],renewables:Renewables{solar_thermal_kwh_a:0.},cooling:Cooling(true)};
 assert_eq!(test(&doc,20.,10.,20.,20.,10.),[(CheckStatus::UnverifiedBasis,false);3]);
 doc.cooling=Cooling(false);
 assert_eq!(test(&doc,20.,10.,20.,20.,10.),[(CheckStatus::UnverifiedBasis,false),(CheckStatus::NotApplicable,false),(CheckStatus::UnverifiedBasis,false)]);
 doc.elements[0].kind=Kind(false); doc.cooling=Cooling(true);
 assert_eq!(test(&doc,20.,10.,20.,20.,10.),[(CheckStatus::Pass,true);3]);
 println!("production predicate and extracted status/remedy branches: 3 scenarios passed");
}
'''
replacements = {'HELPER':helper, 'HEAT_BRANCH':solar_branch(heat), 'COOL_BRANCH':solar_branch(cool), 'PRIMARY_BRANCH':solar_branch(primary), 'PRIMARY_STATUS':primary_status, 'HEAT_CONDITION':condition(heat,'if !missing_solar && q_h > q_h_ref'), 'COOL_CONDITION':condition(cool,'if !missing_solar && q_c > limit'), 'PRIMARY_CONDITION':condition(primary,'if !missing_solar && q_p > limit')}
for key,value in replacements.items(): rust=rust.replace(key,value)
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(prefix='solar-verdict-', dir=generated) as d:
    source=Path(d)/'harness.rs'; binary=Path(d)/'harness'; source.write_text(rust)
    subprocess.run(['rustc','+nightly-2026-07-20','--edition=2021','-Awarnings',str(source),'-o',str(binary)],check=True)
    subprocess.run([str(binary)],check=True)

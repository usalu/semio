from pathlib import Path
import json, sqlite3, subprocess, tempfile
plugin=Path('✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d')
tool=next(path for path in plugin.rglob('🦀️.rs') if path.parent.name=='🪺️nest' and '🛠️tools' in str(path))
source=tool.read_text(); job=(tool.parent/'🏃️job/🦀️.rs').read_text()
fixture=json.loads((tool.parent/'🧪️tests/🧫️fixtures/curve-fill-stage.json').read_text())
stages=next(line for line in source.splitlines() if line.startswith('pub const STAGES:'))
assignment=next(line.strip() for line in source.splitlines() if 'run.stages[2] = ToolRunStageDefinition' in line)
expr=next(line.strip()[len('stage: '):].removesuffix(',') for line in job.splitlines() if line.strip().startswith('stage: if self.linear_preparation'))
expr=expr.replace('self.', 'job.')
assert 'if request.tool_id == CURVE_FILL_TOOL_ID' in source
with sqlite3.connect(':memory:') as db:
 row=db.execute('select ?, ?, ?, ?', (fixture['stage'],fixture['curve']['id'],fixture['curve']['en'],fixture['sheet']['en'])).fetchone()
 assert row == (2,'curve-ready','Curve ready','Compressing')
driver=r'''
struct LocalizedLabel { en:&'static str, de:&'static str } impl LocalizedLabel { fn native(en:&'static str,de:&'static str)->Self{Self{en,de}} }
struct ToolRunStageDefinition { id:String, label:LocalizedLabel }
struct Run { stages:Vec<ToolRunStageDefinition> }
STAGES
struct Preparation(bool); impl Preparation { fn warm_progress(&self)->Option<(usize,usize)>{self.0.then_some((0,0))} }
struct Session; struct Metrics { phase:u16 } impl Session { fn metrics(&self)->Metrics {Metrics {phase:2}} }
struct Job {linear_preparation:Option<Preparation>,linear:Option<()>,session:Session} struct View {phase:&'static str}
const LINEAR_WARM_STAGE:u16=4;const NEST_PREPARE_STAGE:u16=3;fn phase_stage(_:u16)->u16{2}
fn stage(job:&Job, view:&View, preparing_sheet:bool)->u16 {EXPR}
fn main(){
 let mut run=Run{stages:STAGES.iter().map(|(id,en,de)|ToolRunStageDefinition{id:(*id).into(),label:LocalizedLabel::native(en,de)}).collect()};
 let sheet_id=run.stages[2].id.clone();let sheet_en=run.stages[2].label.en;let sheet_de=run.stages[2].label.de;
 ASSIGNMENT
 assert_eq!((run.stages[2].id.as_str(),run.stages[2].label.en,run.stages[2].label.de),(CURVE_ID,CURVE_EN,CURVE_DE));
 assert_eq!((sheet_id.as_str(),sheet_en,sheet_de),(SHEET_ID,SHEET_EN,SHEET_DE));
 let mut j=Job{linear_preparation:None,linear:Some(()),session:Session};assert_eq!(stage(&j,&View{phase:"done"},false),2);assert_eq!(stage(&j,&View{phase:"constructing"},false),0);
 j.linear_preparation=Some(Preparation(false));assert_eq!(stage(&j,&View{phase:"preparing"},false),3);j.linear_preparation=Some(Preparation(true));assert_eq!(stage(&j,&View{phase:"warming"},false),4);
 j.linear=None;j.linear_preparation=None;assert_eq!(stage(&j,&View{phase:""},false),2);
}
'''.replace('STAGES\n',stages+'\n',1).replace('ASSIGNMENT',assignment).replace('EXPR',expr)
for name,group,key in [('CURVE_ID','curve','id'),('CURVE_EN','curve','en'),('CURVE_DE','curve','de'),('SHEET_ID','sheet','id'),('SHEET_EN','sheet','en'),('SHEET_DE','sheet','de')]: driver=driver.replace(name,json.dumps(fixture[group][key],ensure_ascii=False))
generated=Path(__file__).parent/'🗑️generated';generated.mkdir(exist_ok=True)
with tempfile.TemporaryDirectory(dir=generated) as d:
 d=Path(d);(d/'test.rs').write_text(driver);subprocess.run(['rustup','run','stable','rustc','--edition=2021',str(d/'test.rs'),'-o',str(d/'test')],check=True);subprocess.run([str(d/'test')],check=True)
print('Dedicated Curve Fill stage and unchanged sheet label match EN/DE fixture and SQLite.')

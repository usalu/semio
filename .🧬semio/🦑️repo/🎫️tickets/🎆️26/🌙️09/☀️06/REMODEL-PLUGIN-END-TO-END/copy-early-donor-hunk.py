from pathlib import Path
import json,sqlite3,subprocess
root=Path.cwd();base=root/'🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin';ladder=(base/'🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs').read_text();parent=(base/'🗃️document/🗄️document-archive-load/📥️paged-parent.rs').read_text();rows=json.loads((base/'🗃️document/🧪️tests/🚪️public/folder-history.json').read_text())
db=sqlite3.connect(':memory:')
for row in rows:
 allowed=db.execute('select ? = ? and (? = ? or (? != ? and ? = ?))',(row['schema'],row['expectedSchema'],row['backing'],'command',row['backing'],'command',row['history'],row['label'])).fetchone()[0]
 assert bool(allowed)==row['allowed']
start=ladder.index('            ActiveDocumentArchiveLoadPhase::DecodeHead => {');yield_end=ladder.index('                if active.intent == ArchiveLoadIntent::Copy {',start);prefix=ladder[ladder.index('                }',ladder.index('                if cx.should_yield()',start))+18:yield_end]
def extract(s,needle):
 i=s.index(needle);b=s.index('{',i);d=1;j=b+1
 while d:
  if s[j]=='{':d+=1
  if s[j]=='}':d-=1
  j+=1
 return s[i:j]
helper=extract(parent,'pub fn history_matches(') if 'pub fn history_matches(' in parent else ''
case=[]
for row in rows:
 if row['expectedSchema']!='schema-1': raise Exception('unexpected schema')
 args=','.join(json.dumps(row[k]) for k in ('backing','label','history','schema'))
 case.append('assert_eq!(run('+args+').is_ok(),'+str(row['allowed']).lower()+');')
program=r'''
struct A; impl A{const DOCUMENT_SCHEMA:&'static str="schema-1";}
struct Error; fn missing(_: &'static str)->Error{Error}
struct Parent{command:bool,label:String}
impl Parent{fn is_command_backing(&self)->bool{self.command}fn folder_document_matches(&self,id:&str)->bool{!self.label.is_empty()&&self.label==id} HELPER }
struct History{doc_id:String,schema:String}struct Active{paged_parent:Option<Parent>,decoded_history:Option<History>}
fn run(backing:&str,label:&str,history:&str,schema:&str)->Result<String,Error>{
 let mut active=Active{paged_parent:Some(Parent{command:backing=="command",label:label.into()}),decoded_history:Some(History{doc_id:history.into(),schema:schema.into()})};
 PREFIX
 active.decoded_history.as_mut().unwrap().doc_id="target-b".into(); Ok(active.decoded_history.unwrap().doc_id)
}
fn main(){ CASES }
'''.replace('HELPER',helper).replace('PREFIX',prefix).replace('CASES','\n'.join(case))
out=root/'.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END/🗑️generated/28/copy-early-donor';out.mkdir(parents=True,exist_ok=True)
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc';subprocess.run([str(rustc),'--edition=2021','-Awarnings','-','-o',str(out/'check')],input=program,text=True,check=True,timeout=12);subprocess.run([str(out/'check')],check=True,timeout=5);print('actual DecodeHead prefix and source predicate matched neutral donor cases and SQLite')

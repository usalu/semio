from pathlib import Path
import json, subprocess
root = Path.cwd()
base = root / '✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering'
source = (base / 'layout.rs').read_text()
marker = source[source.index('#[derive(Clone, Copy)]\nenum MarkerKind'):source.index('\n/// 📖️ One borrowed story exposed')]
story = source[source.index('/// 📖️ One borrowed story exposed'):source.index('\nfn story_map(')]
fixtures = root / '✏️s/🔌️plugins/📑️tender/🧪️tests'
def lit(x): return json.dumps(x, ensure_ascii=False)
def value(x):
    if isinstance(x,dict): return 'Value::Object(['+','.join('('+lit(k)+'.into(),'+value(v)+')' for k,v in x.items())+'].into_iter().collect())'
    if isinstance(x,str): return 'Value::Text('+lit(x)+'.into())'
    return 'Value::Null'
header = r'''#![allow(dead_code)]
use std::collections::BTreeMap;
#[derive(Clone)] enum Value { Null, Text(String), Object(BTreeMap<String,Value>) }
static NULL: Value = Value::Null;
impl std::ops::Index<&str> for Value { type Output = Value; fn index(&self, key:&str)->&Value { match self { Value::Object(x)=>x.get(key).unwrap_or(&NULL), _=>&NULL } } }
impl Value { fn as_object(&self)->Option<&BTreeMap<String,Value>> { if let Value::Object(x)=self {Some(x)} else {None} } }
impl PartialEq<&str> for Value { fn eq(&self, s:&&str)->bool { matches!(self,Value::Text(x) if x == *s) } }
'''
checks = []
for row in json.loads((fixtures/'native-layout-markers.json').read_text()):
    vals = ','.join(value(v) for v in row['entries'])
    kind = 'Unpriced' if row['kind']=='unpriced' else 'Simplified'
    required = str(row['required']).lower(); valid = str(row['valid']).lower()
    checks.append('{let values=vec!['+vals+']; let mut s=MarkerCheckState::new(&values,MarkerKind::'+kind+','+required+'); let valid=loop{let t=s.advance(&values,1);assert!(t.work<=1);match t.result{MarkerResult::Pending=>{},MarkerResult::Valid=>break true,MarkerResult::Invalid=>break false,_=>panic!()}};assert_eq!(valid,'+valid+');}')
header2 = r'''
struct Source(Vec<Option<(String,String,bool)>>);
impl LayoutStorySource for Source { fn identity(&self)->usize { self.0.as_ptr() as usize } fn story_count(&self)->usize { self.0.len() } fn story(&self,i:usize)->Option<LayoutStoryRef<'_>> { let (id,content,styles)=self.0.get(i)?.as_ref()?; Some(LayoutStoryRef{id,content,style_runs_are_array:*styles}) } }
'''
for row in json.loads((fixtures/'native-layout-stories.json').read_text()):
    vals=[]
    for item in row['stories']:
        if not isinstance(item,dict) or not isinstance(item.get('id'),str) or not isinstance(item.get('content'),str): vals.append('None')
        else: vals.append('Some(('+lit(item['id'])+'.into(),'+lit(item['content'])+'.into(),'+str(isinstance(item.get('styleRuns'),list)).lower()+'))')
    checks.append('{let source=Source(vec!['+','.join(vals)+']); let mut s=LayoutStoryIndexState::new(&source,LayoutStoryIndexState::birth_bytes()).unwrap().unwrap();let valid=loop{let t=s.advance(&source,1);assert!(t.work<=1);match t.result{Ok(false)=>{},Ok(true)=>break true,Err(_)=>break false}};assert_eq!(valid,'+str(row['valid']).lower()+');}')
wrapper = header+marker+story+header2+'\nfn main(){'+''.join(checks)+'}\n'
out = Path(__file__).parent/'🗑️generated/tender-state-probe'
subprocess.run(['rustc','--edition=2021','--crate-name','tender_state_probe','-o',str(out),'-'], input=wrapper, text=True, check=True)
try: subprocess.run([str(out)],check=True)
finally: out.unlink(missing_ok=True)

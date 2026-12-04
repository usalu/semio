"""🧪 Exercise actual retained XML removal and rollback against ElementTree."""
import ast
from pathlib import Path
import json
import shutil
import subprocess
import tempfile
from xml.etree import ElementTree as ET

ticket=Path(__file__).parent
source=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧬️schema/🔺️diff/retained-splice.rs').resolve()
tree=ast.parse((ticket/'audit-xml-retained-splice.py').read_text())
raw=next(n.value for n in ast.walk(tree) if isinstance(n,ast.Constant) and isinstance(n.value,str) and n.value.startswith('\n#![allow(dead_code'))
header=raw.split('fn main(){',1)[0].replace('PROJECTION',str(source))
root=ET.fromstring('<root><n>a</n><n>b</n><n>c</n><n>d</n></root>');root[2].text='modified';root.remove(root[1]);expected=[x.text for x in root]
law=r'''
fn main(){use retained_clone::RetainedCloneRef;use live::RetainedXmlChildRemoval as C;
 let original=XmlNode::Element{children:vec![text("a"),text("b"),text("c"),text("d")]};let source=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 for cut in 0..8{let mut target=Vec::with_capacity(8);target.extend([text("a"),text("b"),text("modified"),text("d")]);let backing=target.as_ptr();let old=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();let mut owner=None;
  let mut denied=effect(C::birth_demand().copy_bytes,1,1);assert!(C::receive(source,&mut target,1,&mut owner,&mut denied).result.unwrap().is_none());assert!(owner.is_none());
  let mut paid=effect(C::birth_demand().copy_bytes,2,1);assert!(C::receive(source,&mut target,1,&mut owner,&mut paid).result.unwrap().is_some());
  let mut steps=0;while steps<cut&&!owner.as_ref().unwrap().ready(){let mut short=effect(C::step_demand().copy_bytes-1,2,1);assert!(owner.as_mut().unwrap().advance(source,&mut target,&mut short).result.unwrap().is_none());assert_eq!(short.done,0);let mut paid=effect(C::step_demand().copy_bytes,2,1);owner.as_mut().unwrap().advance(source,&mut target,&mut paid).result.unwrap();steps+=1;}
  let foreign=RetainedCloneRef{v:&original,id:(9,0,&original as *const _ as usize,0)};assert!(owner.as_mut().unwrap().advance(foreign,&mut target,&mut effect(usize::MAX,2,1)).result.is_err());
  if cut==7 {assert!(owner.as_ref().unwrap().ready());assert_eq!(labels(&target),EXPECTED);let ptrs=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();assert_eq!(ptrs,vec![old[0],old[2],old[3]]);let mut removed=None;C::finish(&mut owner,source,&mut target,&mut removed,&mut effect(C::finish_demand().copy_bytes,2,1)).result.unwrap();assert!(owner.is_none());assert_eq!(match removed.unwrap(){XmlNode::Text{text}=>text.as_ptr(),_=>panic!()},old[1]);}
  else{let mut bad=effect(usize::MAX,2,2);assert!(C::cancel(&mut owner,source,&mut target,&mut bad).result.is_err());for _ in 0..16{if owner.is_none(){break}C::cancel(&mut owner,source,&mut target,&mut effect(usize::MAX,2,1)).result.unwrap();}assert!(owner.is_none());assert_eq!(labels(&target),vec!["a","b","modified","d"]);assert_eq!(target.as_ptr(),backing);let ptrs=target.iter().map(|n|match n{XmlNode::Text{text}=>text.as_ptr(),_=>panic!()}).collect::<Vec<_>>();assert_eq!(ptrs,old);}
 }
 println!("live XML removal preserved modified survivors and restored every cancellation cut in shaped source fixture");
}
'''.replace('EXPECTED','vec!['+','.join(json.dumps(x) for x in expected)+']')
with tempfile.TemporaryDirectory(dir=ticket/'🗑️generated') as d:
    d=Path(d);src=d/'law.rs';src.write_text(header+law)
    subprocess.run([shutil.which('rustc'),'--edition=2021','-A','warnings',str(src),'-o',str(d/'law')],check=True,timeout=30)
    subprocess.run([str(d/'law')],check=True,timeout=10)

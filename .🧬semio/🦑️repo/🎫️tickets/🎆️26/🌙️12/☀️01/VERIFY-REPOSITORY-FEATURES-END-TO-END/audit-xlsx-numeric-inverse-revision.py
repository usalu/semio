"""🧪 Compare real retained insertion revision for numeric cell paths with independent XML."""
from pathlib import Path
import runpy,tempfile,subprocess,shutil,sys
import xml.dom.minidom as xml
previous=Path(__file__).parent/'audit-xlsx-insertion-revision.py'
text=previous.read_text();text=text[:text.index('with tempfile.TemporaryDirectory(prefix="insertion-revision-"')]
prior={'__file__':str(previous),'__name__':'revision_fixture'};exec(compile(text,str(previous),'exec'),prior)
prior['includes']+='use replacement::*;\n'
header,word,subtree,rust=prior['header'],prior['word'],prior['document_subtree'],prior['rust']
def revision(root,path):
 binary=b'';node=root
 for index in path:
  binary+=header(node)+word(index)+b''.join(map(header,node.childNodes));node=node.childNodes[index]
 binary+=subtree(node);value=0xcbf29ce484222325
 for byte in binary:value=((value^byte)*0x100000001b3)&((1<<64)-1)
 return f'{value:016x}'
cases=[('<worksheet><!--head--><sheetData><row r="2"/></sheetData></worksheet>','<c r="B2"><v>12.5</v></c>','<worksheet><!--head--><sheetData><row r="2"><c r="B2"><v>12.5</v></c></row></sheetData></worksheet>','WorksheetChildInsertion::Cell{sheet_data:1,row:0,cell:0}'),('<worksheet><!--head--><sheetData/></worksheet>','<row r="2"><c r="B2"><v>12.5</v></c></row>','<worksheet><!--head--><sheetData><row r="2"><c r="B2"><v>12.5</v></c></row></sheetData></worksheet>','WorksheetChildInsertion::Row{sheet_data:1,row:0}')]
scheduler=prior['scheduler'].replace('copy,select,[1usize],seed','copy,select,[1usize,0,0],seed').replace('assert_eq!(path,[1])','assert_eq!(path,[1,0,0])')
tests=[]
for before,added,after,site in cases:
 root=xml.parseString(before).documentElement;inserted=xml.parseString(added).documentElement;post=xml.parseString(after).documentElement;expected=revision(post,[1,0,0])
 tests.append(f"""{{let original={rust(root)};let inserted={rust(inserted)};let materialized={rust(post)};let site={site};let mut cold=RevisionHashStream::default();cold.append_address_in(&MaterializedRevisionView::new(&materialized),&[1,0,0]).unwrap();assert_eq!(cold.revision(),"{expected}");let source=Arc::new(Source{{root:original,inserted}});assert_eq!(run(&source,site,None,false,RevisionHashStream::default()),Ok(cold));for cut in 0..8{{assert_eq!(run(&source,site,Some(cut),false,RevisionHashStream::default()),Err("revision cancelled"));}}}}""")
ticket=Path(__file__).parent
with tempfile.TemporaryDirectory(prefix='numeric-inverse-revision-',dir=ticket/'🗑️generated') as d:
 d=Path(d);src=d/'law.rs';exe=d/'law';src.write_text(prior['support']+prior['revision']+prior['includes']+'use removal::*;use insertion::*;\n'+scheduler+'fn main(){'+''.join(tests)+'}');subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
print('Real retained numeric inverse revisions match independent materialized XML')

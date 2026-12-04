"""🧪 Compare combined successor overlays with independent XML and both revision cursors."""
import ast,json,shutil,subprocess,sys,tempfile
from pathlib import Path
from xml.dom import minidom as xml
ticket=Path(__file__).parent
repo=Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx');module=next(repo.rglob('🧭️revision/🦀️.rs'));source=module.read_text();begin=source.rfind('#[derive',0,source.index('pub struct RevisionHashStream'));revision=source[begin:]
previous=ast.parse((ticket/'audit-xlsx-sparse-undo-revision.py').read_text());selected=[]
for node in previous.body:
 if isinstance(node,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='support' for t in node.targets):selected.append(node)
 if isinstance(node,ast.FunctionDef) and node.name in ('word','field','header','document_subtree','revision_of','string','rust'):selected.append(node)
exec(compile(ast.Module(body=selected,type_ignores=[]),'<independent-oracle>','exec'))
modules={'stable':'🌿️stable-traversal/🦀️.rs','removal':'removal.rs','insertion':'insertion.rs','address':'🧭️stable-address/🦀️.rs'};includes=''.join(f'#[path="{(module.parent/path).resolve()}"] mod {name};\n' for name,path in modules.items())
law=r'''
use removal::*;use insertion::*;
fn check<V:stable::StableRevisionView>(view:&V,path:&[usize],expected:&str){
 let before=ALLOCATIONS.load(Ordering::Relaxed);let mut direct=RevisionHashStream::default();direct.append_address_in(view,path).unwrap();assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),before);assert_eq!(direct.revision(),expected);
 let mut pos=RevisionAddressCursor::default();let mut hash=RevisionHashStream::default();let mut frames=[RevisionTreeFrame::default();16];loop{let(w,status)=pos.advance_in(&mut hash,view,path,&mut frames,16).unwrap();assert!(w<=16);if status==RevisionTreeStatus::Complete{break}}assert_eq!(hash,direct);
 let mut stable=address::StableRevisionAddressCursor::new(view,path);let mut slots=[None;16];let mut actual=RevisionHashStream::default();loop{let(w,status)=stable.advance(&mut actual,&mut slots,1).unwrap();assert!(w<=1);if status==stable::StableRevisionStatus::Complete{break}}assert_eq!(actual,direct);
}
'''
tests=[]
for c in json.loads((ticket/'xlsx-successor-revision-overlay-cases.json').read_text()):
 original=xml.parseString(c['original']).documentElement;removed=xml.parseString(c['removed']).documentElement;row=original.childNodes[0].childNodes[c['row']];node=row.childNodes[c['cell']];postrow=removed.childNodes[0].childNodes[c['row']];assert postrow.childNodes[c['successor']-1].getAttribute('r')==c['value'];expected=revision_of(removed,0);back=revision_of(original,0)
 tests.append(f'''{{ let original={rust(original)};let removed={rust(removed)};let inserted={rust(node)};let site=WorksheetChildRemoval::Cell{{sheet_data:0,row:{c['row']},cell:{c['cell']}}};let before=ALLOCATIONS.load(Ordering::Relaxed);let view=WorksheetRemovalView::with_anchored_successor(&original,site,{c['successor']},"{c['value']}").unwrap();assert_eq!(ALLOCATIONS.load(Ordering::Relaxed),before);check(&view,&[0],"{expected}");let insertion=WorksheetChildInsertion::Cell{{sheet_data:0,row:{c['row']},cell:{c['cell']}}};let view=WorksheetInsertionView::with_unanchored_successor(&removed,&inserted,insertion,{c['successor']-1}).unwrap();check(&view,&[0],"{back}");assert!(WorksheetInsertionView::with_unanchored_successor(&original,&inserted,insertion,{c['successor']}).is_err());}}''')
with tempfile.TemporaryDirectory(prefix='successor-revision-',dir=ticket/'🗑️generated') as d:
 src=Path(d)/'law.rs';exe=Path(d)/'law';src.write_text(support+revision+includes+law+'fn main(){'+''.join(tests)+'}');subprocess.run([shutil.which('rustc'),'--edition=2021','-Awarnings',str(src),'-o',str(exe)],check=True,timeout=60);subprocess.run([str(exe)],check=True,timeout=30)
from io import BytesIO
from zipfile import ZipFile, ZIP_DEFLATED
from xml.etree import ElementTree as ET
from openpyxl import Workbook,load_workbook
w=Workbook();w.active['A1']=1;w.active['B1']=2;raw=BytesIO();w.save(raw)
with ZipFile(raw) as z: package={name:z.read(name) for name in z.namelist()}
path='xl/worksheets/sheet1.xml';root=ET.fromstring(package[path]);ns={'m':'http://schemas.openxmlformats.org/spreadsheetml/2006/main'};row=root.find('m:sheetData/m:row',ns);cells=row.findall('m:c',ns);cells[1].attrib.pop('r');row.remove(cells[0]);cells[1].set('r','B1');package[path]=ET.tostring(root,encoding='utf-8',xml_declaration=True)
output=BytesIO()
with ZipFile(output,'w',ZIP_DEFLATED) as z:
 for name,data in package.items():z.writestr(name,data)
loaded=load_workbook(output);assert loaded.active['A1'].value is None and loaded.active['B1'].value==2
print('Combined append/removal revisions match independent XML in positional and stable one-unit cursors')

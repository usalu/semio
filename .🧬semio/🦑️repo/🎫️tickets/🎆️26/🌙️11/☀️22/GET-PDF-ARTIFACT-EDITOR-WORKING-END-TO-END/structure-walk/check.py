from pathlib import Path
import os
import subprocess
root = Path.cwd()
ticket = Path(__file__).parent
p = root / '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🔭️view/♿️accessibility/🏷️structure/🦀️.rs'
subprocess.run(['python3',str(ticket/'oracle.py')],check=True)
source = p.read_text(encoding='utf-8').split('\nfn replaced(')[0]
source = '\n'.join(line for line in source.splitlines() if not line.startswith('//!') and line != 'use super::*;' and not line.startswith('use semio_s_artifact_stdio_pdf_snapshot_2'))
if 'pub fn structure_scan(' not in source:
 a=source.index('    fn kids(')
 b=source.index('\n}\n\n/// 🖼️ Every figure',a)
 source=source[:a]+(ticket/'kids.rs').read_text(encoding='utf-8')+source[b:]+'\n'+(ticket/'scan.rs').read_text(encoding='utf-8')
 print('testing detached candidate')
else:
 print('testing exact mounted walker and scan')
pre=r'''
mod semio_ui_contract { pub const UI_TEXT_MAX_BYTES:usize=512; }
#[derive(Clone,Copy,Debug,PartialEq,Eq)] struct ObjRef { num:u32, gen:u32 }
#[derive(Clone,Debug)] struct PdfDictEntry { key:String, value:PdfObject }
#[derive(Clone,Debug)] enum PdfObject { Dict(Vec<PdfDictEntry>), Stream { dict:Vec<PdfDictEntry> }, Array(Vec<PdfObject>), Ref(ObjRef), Int(i64), Name(String), Text(String), Str(Vec<u8>) }
struct Object { id:ObjRef, value:PdfObject }
struct Page { struct_parents:Option<i32> }
struct PdfSnapshot { objects:Vec<Object>, pages:Vec<Page>, catalog_extra:Vec<PdfDictEntry> }
fn decode_text_string(_: &[u8])->String { String::new() }
fn d(key:&str,value:PdfObject)->PdfDictEntry { PdfDictEntry{key:key.into(),value} }
fn r(n:u32)->ObjRef { ObjRef{num:n,gen:0} }
fn element(role:&str,kids:PdfObject)->PdfObject { PdfObject::Dict(vec![d("S",PdfObject::Name(role.into())),d("K",kids)]) }
'''
post=r'''
fn mark_scope() {
    fn mcr(page: ObjRef, id: i64, stream: Option<ObjRef>) -> PdfObject {
        let mut entries = vec![d("Type",PdfObject::Name("MCR".into())), d("Pg",PdfObject::Ref(page)), d("MCID",PdfObject::Int(id))];
        if let Some(stream) = stream { entries.push(d("Stm",PdfObject::Ref(stream))); }
        PdfObject::Dict(entries)
    }
    let body = PdfObject::Dict(vec![d("S",PdfObject::Name("Figure".into())), d("Pg",PdfObject::Ref(r(100))),
        d("K",PdfObject::Array(vec![PdfObject::Int(0),mcr(r(200),7,None),mcr(r(100),5,Some(r(300))),
          mcr(r(100),-1,None),mcr(r(99),6,None)]))]);
    let snapshot=PdfSnapshot{objects:vec![Object{id:r(20),value:body}],pages:vec![],catalog_extra:vec![]};
    let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:[((100,0),0),((200,0),1)].into_iter().collect(),seen:HashSet::new(),visited:0,figures:vec![]};
    let first=PdfObject::Ref(r(20));
    assert!(!walk.kids(&first,None,None,None));
    let figure=&walk.figures[0];assert_eq!(figure.page,Some(0));
    let observed = SCOPE_OBSERVED;
    assert_eq!(observed,vec![(0,0),(1,7)],"page marks preserve their page and do not claim a Form stream");
}
fn main(){
 mark_scope();
 let initial=PdfObject::Array(vec![PdfObject::Ref(r(1)),PdfObject::Ref(r(3))]);
 let snapshot=PdfSnapshot{objects:vec![Object{id:r(1),value:element("Figure",PdfObject::Array(vec![PdfObject::Int(7),PdfObject::Ref(r(2)),PdfObject::Int(9)]))},Object{id:r(2),value:element("P",PdfObject::Array(vec![PdfObject::Int(8),PdfObject::Ref(r(1))]))},Object{id:r(3),value:element("P",element("Custom",PdfObject::Array(vec![PdfObject::Int(4),PdfObject::Dict(vec![d("Type",PdfObject::Name("MCR".into())),d("MCID",PdfObject::Int(5))])])))}],pages:vec![],catalog_extra:vec![]};
 let mut roles=HashMap::new(); roles.insert("Custom","Figure"); let mut walk=Walk{graph:Graph::new(&snapshot),roles,pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};
 assert!(!walk.kids(&initial,None,None,None));
 assert_eq!(walk.figures.len(),2); assert_eq!(walk.figures[1].key.object,r(3));assert_eq!(walk.figures[1].key.path,vec![0]);assert_eq!(walk.figures[1].marked,vec![4,5]); assert_eq!(walk.figures[0].marked,vec![7,8,9]); assert_eq!(walk.figures[0].key.object,r(1));
 let mut snapshot=snapshot; snapshot.catalog_extra.push(d("StructTreeRoot",PdfObject::Dict(vec![d("K",PdfObject::Ref(r(1)))]))); let scan=structure_scan(&snapshot);assert!(scan.tagged);assert!(!scan.limited);assert_eq!(scan.figures[0].marked,vec![7,8,9]);
 let n=20_001u32; let objects=(1..=n).map(|i|Object{id:r(i),value:element(if i==n {"Figure"} else {"P"},if i==n {PdfObject::Int(4)} else {PdfObject::Ref(r(i+1))})}).collect();
 let snapshot=PdfSnapshot{objects,pages:vec![],catalog_extra:vec![]};
 let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};
 let deep=PdfObject::Ref(r(1)); assert!(walk.kids(&deep,None,None,None));assert_eq!(walk.visited,20_000);assert!(walk.figures.is_empty());
 let snapshot=PdfSnapshot{objects:vec![],pages:vec![],catalog_extra:vec![]};let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};
 let array=PdfObject::Array((0..20_001).map(|x|PdfObject::Int(x)).collect());assert!(walk.kids(&array,None,None,None));assert_eq!(walk.visited,20_000);
 let exact=PdfObject::Array((0..20_000).map(|x|PdfObject::Int(x)).collect());let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};assert!(!walk.kids(&exact,None,None,None));assert_eq!(walk.visited,20_000);
 let snapshot=PdfSnapshot{objects:vec![],pages:vec![],catalog_extra:vec![]};
 let mut nested=element("Figure",PdfObject::Int(17));for _ in 0..19_998 {nested=element("P",nested);}
 let key=ElementKey{object:r(10),path:vec![]};
 let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};
 assert!(!walk.kids(&nested,Some(&key),None,None));assert_eq!(walk.figures[0].key.path.len(),19_999);assert_eq!(walk.figures[0].marked,vec![17]);drop(walk);std::mem::forget(nested);
 let mut nested=PdfObject::Int(1);for _ in 0..201 {nested=element("Figure",nested);}
 let mut walk=Walk{graph:Graph::new(&snapshot),roles:HashMap::new(),pages:HashMap::new(),seen:HashSet::new(),visited:0,figures:vec![]};
 assert!(walk.kids(&nested,Some(&key),None,None));assert!(walk.visited<20_000);
 println!("cycle/order fixture, deep references/inline paths, output budget and 20,001-node deep/wide bounds passed");
}
'''
if "pub page_marks" in source:
 post=post.replace("SCOPE_OBSERVED","figure.page_marks.clone()")
 post=post.replace(".marked,vec![4,5]",".page_marks,Vec::<(usize,i64)>::new()")
 post=post.replace(".marked,vec![7,8,9]",".page_marks,Vec::<(usize,i64)>::new()")
 post=post.replace(".marked,vec![17]",".page_marks,Vec::<(usize,i64)>::new()")
else:
 post=post.replace("SCOPE_OBSERVED","figure.marked.iter().map(|id|(figure.page.unwrap(),*id)).collect::<Vec<_>>()")
gen=ticket.parent/'🗑️generated';gen.mkdir(exist_ok=True)
src=gen/'structure-walk-extract.rs';binary=gen/'structure-walk-check'
try:
 src.write_text(pre+source+post,encoding='utf-8')
 subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--edition=2021','-Awarnings',str(src),'-o',str(binary)],check=True)
 subprocess.run([str(binary)],check=True)
 if os.environ.get('PDF_STRUCTURE_WASM') == '1':
  subprocess.run(['rustup','run','nightly-2026-07-20','rustc','--target','wasm32-wasip2','--crate-type=lib','--edition=2021','-Awarnings','--emit=metadata',str(src),'-o',str(gen/'structure-walk.wasip2.rmeta')],check=True)
  print('exact structure walker wasm32-wasip2 metadata generated')
finally:
 src.unlink(missing_ok=True);binary.unlink(missing_ok=True)

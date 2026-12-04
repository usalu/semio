"""🧪 Exercise actual authorized OPC row projections against the real ZIP preflight."""
from pathlib import Path
import re,runpy,shutil,subprocess,tempfile
T=Path(__file__).parent
fixture=T/"audit-xlsx-opc-single-content-type.py";scope={"__file__":str(fixture)};prefix=fixture.read_text().split("with tempfile.TemporaryDirectory(prefix='opc-shape-'",1)[0];exec(compile(prefix,str(fixture),"exec"),scope);s=scope["rust"]
s+="\nuse content_type_projection as authored_projection;\n"
needle="   let mixed=XlsxDiff{opc:diff.opc.clone(),xml_parts:Some(PartsDelta{modified:vec![]})};"
assert s.count(needle)==1
insert=r"""
   let(q,w)=authored_projection::authored_content_type_quote::<XlsxDiff>().unwrap();
   let denied=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(q.copy_bytes-1,w,9));assert_eq!(denied.work,0);assert!(denied.result.unwrap().is_none());
   let denied=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(q.copy_bytes,w-1,9));assert_eq!(denied.work,0);
   let wrong=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(q.copy_bytes,w,10));assert!(wrong.result.is_err());
   let foreign=retained_clone::RetainedCloneRef{data:&diff,id:(99,0,2,2)};assert!(authored_projection::project_authored_content_type(&native,foreign,source,&mut effect(q.copy_bytes,w,9)).result.is_err());
   let foreign_base=retained_clone::RetainedCloneRef{data:&xlsx,id:(98,0,1,1)};assert!(authored_projection::project_authored_content_type(&native,patch,foreign_base,&mut effect(q.copy_bytes,w,9)).result.is_err());
   let projected=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(q.copy_bytes,w,9));
   match shape{
    "default-insert"=>{let(v,_)=projected.result.unwrap().unwrap();assert_eq!(v.edit,OpcContentTypeIndexEdit::Insert(1));assert_eq!(v.list,OpcContentTypeList::Defaults);assert_eq!((v.name.get().as_str(),v.value.get().as_str()),("bin","type/bin"));let(_,OpcContentTypeEdit::Insert(row))=diff.opc.as_ref().unwrap().single_content_type_edit().unwrap()else{panic!()};assert!(std::ptr::eq(v.name.get(),&row.row.name)&&std::ptr::eq(v.value.get(),&row.row.content_type));},
    "override-update"=>{let(v,_)=projected.result.unwrap().unwrap();assert_eq!(v.edit,OpcContentTypeIndexEdit::Modify(0));assert_eq!(v.list,OpcContentTypeList::Overrides);assert_eq!((v.name.get().as_str(),v.value.get().as_str()),("/xl/a.xml","type/new"));let(_,OpcContentTypeEdit::Modify(row))=diff.opc.as_ref().unwrap().single_content_type_edit().unwrap()else{panic!()};assert!(std::ptr::eq(v.name.get(),&row.id)&&std::ptr::eq(v.value.get(),row.patch.content_type.as_ref().unwrap()));},
    _=>assert!(projected.result.is_err()),
   }
"""
s=s.replace(needle,insert+needle)
with tempfile.TemporaryDirectory(dir=T/"🗑️generated") as d:
 src=Path(d)/"law.rs";exe=Path(d)/"law";src.write_text(s);subprocess.run([shutil.which("rustc"),"--edition=2021","-Awarnings",str(src),"-o",str(exe)],check=True);subprocess.run([str(exe)],check=True)
print("actual ZIP preflight and XLSX authored row projections preserve identities and budgets")

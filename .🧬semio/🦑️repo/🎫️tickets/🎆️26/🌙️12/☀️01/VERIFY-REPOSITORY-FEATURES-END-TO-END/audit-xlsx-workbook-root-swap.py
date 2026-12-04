"""🧪 Exercise actual workbook-root physical swaps against an OpenPyXL XML oracle."""
from pathlib import Path
import runpy, shutil, subprocess, tempfile, sys
ticket=Path(__file__).parent
sys.path.insert(0,str(ticket/"🗑️generated/openpyxl"))
from openpyxl.xml.functions import fromstring, tostring
base=runpy.run_path(str(ticket/"audit-xlsx-sparse-swap.py"))
import json
fixture=json.loads((ticket/"workbook-root-swap-cases.json").read_text())
root=fromstring(fixture["xml"])
expected=[]
for operation in ("insert","replace","remove"):
    copy=fromstring(tostring(root))
    if operation=="insert": copy.insert(1,fromstring("<definedNames/>"))
    if operation=="replace": copy[1]=fromstring("<newCalcPr/>")
    if operation=="remove": del copy[1]
    expected.append([node.tag for node in copy])
    assert expected[-1]==fixture[operation]
law=base["law"]
addition=r'''
 let original=XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(element(vec![text("sheets"),text("calcPr"),text("extLst")]))}}]};
 let root=original.xml_parts[0].document.root.as_ref().unwrap();
 let orig=RetainedCloneRef{v:&original,id:(8,0,&original as *const _ as usize,0)};
 let rootref=RetainedCloneRef{v:root,id:(8,0,root as *const _ as usize,0)};
 let target=T::Root{part:0};
 let projected=live::project_worksheet_parent(orig,target,&mut effect(live::worksheet_parent_demand().copy_bytes,11,1)).result.unwrap().unwrap();
 assert!(std::ptr::eq(projected.get(),root));
 for (operation,expected) in [("insert",EXPECT0),("replace",EXPECT1),("remove",EXPECT2)] {
   for commit in [false,true] {
     let mut post=XlsxSnapshot{xml_parts:vec![Part{document:Document{root:Some(root.clone())}}]};
     let old=match post.xml_parts[0].document.root.as_ref().unwrap(){XmlNode::Element{children}=>children.as_ptr(),_=>panic!()};
     let children=match root {XmlNode::Element{children}=>children,_=>panic!()};
     let mut candidate=children.clone();
     match operation {"insert"=>candidate.insert(1,text("definedNames")),"replace"=>candidate[1]=text("newCalcPr"),_=>{candidate.remove(1);}}
     let fresh=candidate.as_ptr();let mut staged=Some(candidate);let mut owner=None;
     assert!(C::receive(orig,rootref,&mut post,target,&mut staged,&mut owner,&mut effect(C::birth_demand().copy_bytes,2,1)).result.unwrap().is_some());
     let swap=owner.as_mut().unwrap();
     assert!(swap.set_applied(true,orig,rootref,&mut post,&mut effect(C::swap_demand().copy_bytes-1,2,1)).result.unwrap().is_none());
     assert!(swap.set_applied(true,orig,rootref,&mut post,&mut effect(C::swap_demand().copy_bytes,2,2)).result.is_err());
     swap.set_applied(true,orig,rootref,&mut post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.unwrap();
     assert_eq!(labels(post.xml_parts[0].document.root.as_ref().unwrap()),expected);
     if !commit {swap.set_applied(false,orig,rootref,&mut post,&mut effect(C::swap_demand().copy_bytes,2,1)).result.unwrap();}
     let mut held=None;C::handback(&mut owner,orig,rootref,&mut post,&mut held,&mut effect(C::handback_demand().copy_bytes,2,1)).result.unwrap();
     assert_eq!(held.unwrap().as_ptr(),if commit {old}else{fresh});
   }
 }
'''
import json
for i,items in enumerate(expected): addition=addition.replace("EXPECT"+str(i),"vec!["+",".join(json.dumps(x) for x in items)+"]")
law=law.replace(' println!("live XLSX worksheet',addition+' println!("live XLSX worksheet',1)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
    src=Path(d)/"law.rs";src.write_text(law)
    subprocess.run([shutil.which("rustc"),"--edition=2021","-A","warnings",str(src),"-o",str(Path(d)/"law")],check=True)
    subprocess.run([str(Path(d)/"law")],check=True)
print("workbook root insert/replace/remove matched OpenPyXL XML; paid rollback and issuer denial passed")

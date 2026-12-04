"""🧪 Exercise actual ZIP row staging and cancellation against authenticated projections."""
from pathlib import Path
fixture=Path(__file__).with_name("audit-xlsx-authored-content-type-projection.py")
s=fixture.read_text()
marker="with tempfile.TemporaryDirectory(dir=T/\"🗑️generated\") as d:"
assert s.count(marker)==1
insert=r'''
needle="   let projected=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(q.copy_bytes,w,9));"
assert s.count(needle)==1
extra=r"""
   if matches!(shape,"default-insert"|"override-update"){
    let (projected,_)=authored_projection::project_authored_content_type(&native,patch,source,&mut effect(usize::MAX,w,9)).result.unwrap().unwrap();
    for cut in 0..50{let mut draft=None;content_type_row::OpcContentTypeRowDraft::receive(&projected,&mut draft,&mut effect(usize::MAX,1,9)).unwrap();for _ in 0..cut{if draft.as_ref().unwrap().ready(){break}let mut denied=effect(0,1,9);draft.as_mut().unwrap().advance(&projected,&mut denied).unwrap();assert_eq!(denied.done,0);draft.as_mut().unwrap().advance(&projected,&mut effect(usize::MAX,1,9)).unwrap();}draft.as_mut().unwrap().begin_close(&mut effect(usize::MAX,1,9)).unwrap();for _ in 0..10{if draft.is_none(){break}content_type_row::OpcContentTypeRowDraft::close(&mut draft,&mut effect(usize::MAX,1,9)).unwrap();}assert!(draft.is_none());}
    let mut draft=None;content_type_row::OpcContentTypeRowDraft::receive(&projected,&mut draft,&mut effect(usize::MAX,1,9)).unwrap();while !draft.as_ref().unwrap().ready(){draft.as_mut().unwrap().advance(&projected,&mut effect(usize::MAX,1,9)).unwrap();}
    let mut staged=None;content_type_row::OpcContentTypeRowDraft::take(&mut draft,&projected,&mut staged,&mut effect(usize::MAX,1,9)).unwrap();let location=staged.as_ref().unwrap().location();assert_eq!(location,(projected.list,projected.edit));let mut row=None;assert!(content_type_row::OpcStagedContentTypeRow::take(&mut staged,&mut row,&mut effect(usize::MAX,1,10)).is_err());content_type_row::OpcStagedContentTypeRow::take(&mut staged,&mut row,&mut effect(usize::MAX,1,9)).unwrap();assert_eq!(row.unwrap(),(projected.name.get().clone(),projected.value.get().clone()));
   }
"""
s=s.replace(needle,extra+needle)
'''
s=s.replace(marker,insert+"\n"+marker)
exec(compile(s,str(fixture),"exec"),{"__file__":str(fixture),"__name__":"__main__"})

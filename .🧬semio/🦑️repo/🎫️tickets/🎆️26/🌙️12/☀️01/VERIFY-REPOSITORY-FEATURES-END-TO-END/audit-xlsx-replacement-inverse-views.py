"""🧪 Exercise paid original/admitted inverse views and exact-action replay."""
from pathlib import Path
import tempfile,subprocess
ticket=Path(__file__).parent
fixture=ticket/"audit-xlsx-replacement-decision.py"
scope={"__file__":str(fixture),"__name__":"inverse_views_fixture"}
exec(compile(fixture.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0],str(fixture),"exec"),scope)
support=scope["support"]+"""
pub use replay::reborrow_set_cell_sources;
#[derive(Clone,Copy)]pub struct ReplacementInverseSources<'a>{pub snapshot:Ref<'a,XlsxSnapshot>,pub selection:ReplacementSelectionSources<'a>,pub address:Ref<'a,XlsxCellAddress>,pub worksheet:Ref<'a,XmlNode>,pub before:Ref<'a,XmlNode>,pub after:Ref<'a,XmlNode>,pub path:[usize;3]}
"""
glue=scope["scope"]["scope"]["glue"]
glue=glue.replace("impl StoreCellSource {","""impl StoreCellSource {
 fn reborrow_root<'a>(&self,snapshot:Ref<'a,XlsxSnapshot>,_:Ref<'_,XlsxCellAddress>)->Result<Ref<'a,XmlNode>,ValueError>{Ok(snapshot.project(0,|doc|&doc.root))}
""",1)
root=scope["root"].with_name("inverse-views.rs")
mounts=scope["mounts"]+f'\n#[path="{root.resolve()}"] mod inverse_views;'
needle='    if boolean {let part=&diff.xml_parts.as_ref().unwrap().modified[0];'
extra=r'''
    if !unchanged {
     let selected=owner.selection().unwrap();let binding=owner.publication().unwrap();let patch=Ref{value:&diff,id:55};
     let(q,w)=inverse_views::replacement_inverse_views_quote::<AuthoredDraft>(authored).unwrap();
     RECOVER.with(|v|v.set(false));ACTION.with(|v|v.set(71));let before=used;
     let denied=inverse_views::project_replacement_inverse_views(selected,snapshot,source,binding,patch,&mut issued(&mut used,&mut actual,q,w-1));
     assert!(denied.result.unwrap().is_none());assert_eq!(used,before);
     let(views,receipt,_)=inverse_views::project_replacement_inverse_views(selected,snapshot,source,binding,patch,&mut issued(&mut used,&mut actual,q,w)).result.unwrap().unwrap();
     let original_ids=[views.worksheet.reference_identity(),views.before.reference_identity(),views.after.reference_identity()];
     let quoted=inverse_views::quote_replacement_inverse_views(selected,snapshot,source,binding,patch,|views|Ok([views.worksheet.reference_identity(),views.before.reference_identity(),views.after.reference_identity()])).unwrap();
     assert_eq!(original_ids,quoted);
     let before=used;RECOVER.with(|v|v.set(true));ACTION.with(|v|v.set(72));
     assert!(inverse_views::recover_replacement_inverse_views(&receipt,selected,snapshot,source,binding,patch,&issued(&mut used,&mut actual,q,0)).is_err());
     ACTION.with(|v|v.set(71));let foreign=Ref{value:&diff,id:99};
     assert!(inverse_views::recover_replacement_inverse_views(&receipt,selected,snapshot,source,binding,foreign,&issued(&mut used,&mut actual,q,0)).is_err());
     let again=inverse_views::recover_replacement_inverse_views(&receipt,selected,snapshot,source,binding,patch,&issued(&mut used,&mut actual,q,0)).unwrap();
     assert_eq!(original_ids,[again.worksheet.reference_identity(),again.before.reference_identity(),again.after.reference_identity()]);assert_eq!(used,before);
     RECOVER.with(|v|v.set(false));
    }
'''
assert needle in scope["law"]
law=scope["law"].replace(needle,extra+needle)
with tempfile.TemporaryDirectory(dir=ticket/"🗑️generated") as d:
 p=Path(d)/"law.rs";p.write_text(support+"\n"+mounts+"\n"+scope["scope"]["scope"]["checks"]+glue+law)
 subprocess.run(["rustc","--edition=2021","-Awarnings",str(p),"-o",str(p.with_suffix(""))],check=True,timeout=30)
 subprocess.run([p.with_suffix("")],check=True,timeout=30)
print("Actual inverse views: paid worksheet/cell/admitted diff, wrong action/lease denial and zero-Work replay passed")

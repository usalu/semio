"""🧪 Exercise actual shared-cell source promotion with a shaped authenticated token."""
from pathlib import Path
import sys
ticket=Path(__file__).parent
location=ticket/"audit-xlsx-store-worksheet-location.py"
text=location.read_text().split("\nwith tempfile.TemporaryDirectory",1)[0]
old="part = source[source.index('/// 📦️ Incremental first-match XML part lookup'):source.index('/// 📚️ Resumable selection of the first SpreadsheetML')]"
new="part_source = (base / '🧬️schema/📘️workbook-selection/📦️packages/🦀️rust/🦀️.rs').read_text()\npart = part_source[part_source.index('/// 📦️ Incremental first-match XML part lookup'):]\npart = 'trait XmlPartPaths { fn part_path_at(&self,index:usize)->Option<&str>; } impl XmlPartPaths for XlsxSnapshot { fn part_path_at(&self,index:usize)->Option<&str>{self.xml_parts.get(index).map(|p|p.path.as_str())} }\\n' + part"
assert old in text;text=text.replace(old,new)
env={"__file__":str(location),"__name__":"shared_source_location"};exec(compile(text,str(location),"exec"),env)
fixture=ticket/"audit-xlsx-store-cell-source.py";script=fixture.read_text();script=script.replace("location=runpy.run_path(str(ticket/'audit-xlsx-store-worksheet-location.py'))","location=location_env")
script=script.replace("fixture=json.loads(","""facades += r'''
impl RetainedCloneProgress{fn checked_add(self,other:Self)->Result<Self,ValueError>{Ok(Self{copied_items:self.copied_items+other.copied_items,copied_bytes:self.copied_bytes+other.copied_bytes})}}
#[derive(Clone,Copy)] struct ReplacementCellSources<'a,'b,'c>{worksheet:RetainedCloneRef<'a,XmlNode>,before:RetainedCloneRef<'b,XmlNode>,after:RetainedCloneRef<'c,XmlNode>,path:[usize;3]}
struct ReplacementCellRevision{snapshot:(u64,usize,usize,usize),worksheet:(u64,usize,usize,usize),cell:(u64,usize,usize,usize),token:u64}
impl ReplacementCellRevision{fn token_quote()->RetirementDemand{RetirementDemand{copy_bytes:8,depth:1,..Default::default()}} fn token(&self,snapshot:RetainedCloneRef<'_,XlsxSnapshot>,s:ReplacementCellSources<'_,'_,'_>,effect:&mut RetainedAllocationEffect<'_>)->RetainedWorkOutcome<Option<(u64,RetainedCloneProgress)>>{let before=effect.performed_work();let result=(||{if self.snapshot!=snapshot.reference_identity()||self.worksheet!=s.worksheet.reference_identity()||self.cell!=s.before.reference_identity()||self.cell!=s.after.reference_identity()||s.path!=[0,0,0]{return Err(ValueError::invariant("foreign proof"));}if !effect.performed(4)?{return Ok(None);}Ok(Some((self.token,RetainedCloneProgress{copied_items:1,copied_bytes:8,..Default::default()})))})();RetainedWorkOutcome{result,work:effect.performed_work()-before}}}
'''
fixture=json.loads(""")
script=script.replace("law=r\"\"\"", "cases.append(cases[2].replace('\"shared\"','\"shared-stale\"'))\nlaw=r\"\"\"")
script=script.replace('assert_eq!(actual,Some(expected));','assert_eq!(actual,Some(if expected=="shared-stale"{"shared"}else{expected}));')
needle=' }else{assert!(cursor.position_for(address).is_none());'
extra=r''' }else if expected=="shared"||expected=="shared-stale" {
  assert!(cursor.position_for(address).is_none());let(q,w)=Cursor::shared_revision_sources_quote().unwrap();let mut projection=effect(q.copy_bytes,w);let(sources,_)=cursor.project_shared_revision_sources(source,address,&mut projection).result.unwrap().unwrap();
  let proof=ReplacementCellRevision{snapshot:source.reference_identity(),worksheet:sources.worksheet.reference_identity(),cell:sources.before.reference_identity(),token:u64::from_str_radix(revision,16).unwrap()^u64::from(expected=="shared-stale")};
  let(d,w)=Cursor::shared_promotion_quote().unwrap();let mut denied=effect(d.copy_bytes,w-1);assert!(cursor.promote_shared(source,address,&proof,&mut denied).result.unwrap().is_none());assert!(cursor.position_for(address).is_none());
  let foreign=RetainedCloneRef{value:&snapshot,identity:(999,0,0,0)};let mut paid=effect(d.copy_bytes,w);assert!(cursor.promote_shared(foreign,address,&proof,&mut paid).result.is_err());assert!(cursor.position_for(address).is_none());
  let mut paid=effect(d.copy_bytes,w);assert!(cursor.promote_shared(source,address,&proof,&mut paid).result.unwrap().is_some());assert_eq!(cursor.position_for(address).is_some(),expected=="shared");
'''
assert needle in script;script=script.replace(needle,extra+needle)
exec(compile(script,str(fixture),"exec"),{"__file__":str(fixture),"__name__":"__main__","location_env":env})

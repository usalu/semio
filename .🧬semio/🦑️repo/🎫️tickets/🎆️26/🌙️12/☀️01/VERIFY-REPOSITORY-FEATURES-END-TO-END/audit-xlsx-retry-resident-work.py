"""🧪 Ensure retry never opens local Work while a native payout action is resident."""
from pathlib import Path
fixture=Path(__file__).with_name("audit-xlsx-capture-metadata.py")
s=fixture.read_text()
needle='metadata += r"""\npub fn shaped_accepted_seed'
assert s.count(needle)==1
s=s.replace(needle,'metadata += r"""\npub fn retry_reserved(d:&WorksheetMetadataRejectionDrive)->bool{d.retry.engine.work.is_some()&&d.retry.engine.proof.is_none()}\npub fn shaped_accepted_seed')
needle='  if retry_owner.control_selected(&original_retry).unwrap(){'
assert s.count(needle)>0
s=s.replace(' let mut refuse_publication=publication_refusals;','  let mut resident_observed=false;\n  let mut refuse_publication=publication_refusals;')
s=s.replace(needle,'   if capture_metadata::retry_reserved(&retry_owner){resident_observed=true;assert!(retry_owner.control_selected(&original_retry).unwrap(),"resident native Work cannot admit a local retry transition");}\n'+needle)
s=s.replace(' assert!(retry_owner.terminal_is_empty()&&retry_failure.is_none());','  assert!(resident_observed);assert!(retry_owner.terminal_is_empty()&&retry_failure.is_none());')
exec(compile(s,str(fixture),"exec"),{"__file__":str(fixture),"__name__":"__main__"})
print("resident retry Work always selects native control until its proof settles")

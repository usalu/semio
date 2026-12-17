from pathlib import Path
import hashlib,json
T=Path(__file__).parent; p=T/'🗑️generated'/'archive-target-scan'; h=json.loads((p/'inputs.json').read_text());base=Path(h['path']).read_bytes();candidate=(p/'ladder.rs').read_bytes();assert hashlib.sha256(base).hexdigest()==h['base'];assert hashlib.sha256(candidate).hexdigest()==h['candidate'];s=candidate.decode()
def section(a,b):return s[s.index(a):s.index(b,s.index(a))]
x=section('pub fn drive_document_archive_load_retirements','pub fn expire_stalled_document_archive_loads');assert x.count('document_archive_target(closing)')==2;assert x.index('drive_document_archive_original(same, grant, closing, target)')<x.rindex('document_archive_target(closing)')
y=section('pub fn document_archive_maintenance_is_runnable','pub fn document_load_diagnostic');assert y.count('document_archive_target(false)')==1
print(json.dumps({'exact_preimage':'ok','rescan_after_mutation':'ok','single_selection_for_readonly_quote':'ok'}))

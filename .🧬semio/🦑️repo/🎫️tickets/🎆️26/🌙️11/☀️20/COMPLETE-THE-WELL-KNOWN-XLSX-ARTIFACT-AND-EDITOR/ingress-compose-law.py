import json
import sys
import re
import hashlib
import os
import os
from pathlib import Path
root=Path(__file__).parent
stage=root/'🗑️generated/ingress-compose'
workspace=Path.cwd()
paths=json.loads((stage/'paths.json').read_text())
for dest,row in paths.items():
 data=(stage/row['candidate']).read_bytes()
 assert hashlib.sha256(data).hexdigest()==row['candidate_sha256']
 if row['base'] is None:
  assert len(str(workspace/dest).encode())<=256
 else:
  assert hashlib.sha256((stage/row['base']).read_bytes()).hexdigest()==row['base_sha256']
cargo=(stage/'Cargo.toml').read_text()
section=cargo.split('[dependencies]\n',1)[1]
expected={'name':re.search(r'^name = "([^"]+)"',cargo,re.M).group(1),'workspace':re.search(r'^workspace = "([^"]+)"',cargo,re.M).group(1),'deps':sorted(re.findall(r'^([a-z0-9-]+) = ',section,re.M))}
actual=json.loads(sys.argv[1])
assert actual==expected,(actual,expected)
manifest_rel=next(dest for dest in paths if dest.endswith('/👷️ingress/📦️packages/🦀️rust/Cargo.toml'))
manifest_parent=Path(manifest_rel).parent
for dep,relative in re.findall(r'^([a-z0-9-]+) = \{ path = "([^"]+)" \}',section,re.M):
 target=Path(os.path.normpath(str(manifest_parent/relative)))/'Cargo.toml'
 assert (workspace/target).is_file() or (root/'🗑️generated/pb/tree'/target).is_file(),(dep,target)
workspace_path=Path(os.path.normpath(str(manifest_parent/expected['workspace'])))/'Cargo.toml'
assert (workspace/workspace_path).is_file() or (root/'🗑️generated/pb/tree'/workspace_path).is_file()

prod=(stage/'advance-producer.rs').read_text()
success=(stage/'success.rs').read_text()
submit=(stage/'submit.rs').read_text()
for phrase in ['AdvancePhase::Source','AdvancePhase::Packet','AdvancePhase::Scan','OwnedArgumentSource::receive(args,c.source','ActionPacket::receive(c.source,c.packet','scan_quote.ok_or_else(invalid)']:
 assert phrase in prod,phrase
helper=next(line for line in prod.splitlines() if line.startswith('fn select_phase('))
assert helper in (stage/'phase-fixture.rs').read_text()
assert json.loads(sys.argv[2])==['invalid','scan','packet','invalid','source','invalid','invalid','invalid']
for phrase in ['retire_resident_success_for_driver','close_success_identity','has_no_retained_custody','source_slot','packet_slot']:
 assert phrase in success,phrase
assert 'poll_local_retained' in submit
assert '.clone(' not in prod
lib=(stage/'lib.rs').read_text()
for name in ['advance-producer.rs','recover.rs','success.rs','submit.rs']:assert name in lib
print('ingress package, module paths, source phases and success custody passed')

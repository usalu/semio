#!/usr/bin/env python3
import json
from pathlib import Path
root=Path(__file__).parent
fixture=json.loads((root/'tree-range-actor-source-fixture.json').read_text())
module=next(Path('.cache/drauth/tree').rglob('🌳️tree-range/🦀️.rs')).resolve()
out=root/'🗑️generated'/'range-actor-source';out.mkdir(parents=True,exist_ok=True)
def array(value): return '['+','.join(str(x) for x in bytes.fromhex(value))+']'
def source(row): return 'protocol::LocalInteractionIdentity {app_instance_id:%s,generation:%s,revision:%s,document_revision:%s,topology_revision:%s}'%(row['appInstanceId'],row['generation'],array(row['revision']),array(row['documentRevision']),array(row['topologyRevision']))
base=fixture['original'];variants=[]
for patch in fixture['foreign']:
 row=dict(base);row[patch['field']]=patch['value'];variants.append(source(row))
script='''mod protocol {
 #[derive(Clone, Debug, Eq, PartialEq)]
 pub struct LocalInteractionIdentity { pub app_instance_id: u32, pub generation: u64, pub revision: [u8;32], pub document_revision: [u8;32], pub topology_revision: [u8;32] }
}
'''+f'#[path = "{module}"] mod tree_range;\n'+'''#[test] fn fixture_scope_rejects_foreign_without_consuming() {
 use tree_range::{TreeRangeActorSource,TreeRangeActorCandidates,TreeRangeCandidates};
'''+f'let original=TreeRangeActorSource::from_actor_capture({source(base)});\n'+'''let mut owner:TreeRangeActorCandidates<&str>=TreeRangeCandidates::default();
let lease=owner.begin(original.clone()).unwrap().0;
assert_eq!(owner.finish(lease,&original,"target"),Ok(()));
'''+''.join(f'assert_eq!(owner.take_for_commit(lease,&TreeRangeActorSource::from_actor_capture({variant})),None);\n' for variant in variants)+'''assert_eq!(owner.take_for_commit(lease,&original),Some("target"));
assert_eq!(owner.take_for_commit(lease,&original),None);
}
'''
(out/'test.rs').write_text(script)
print(out/'test.rs')

from pathlib import Path
import hashlib,json
T=Path(__file__).parent; p=T/'🗑️generated'/'shared-capacity-target'; m=json.loads((p/'inputs.json').read_text())
for v in m['preimages'].values():assert hashlib.sha256(Path(v['path']).read_bytes()).hexdigest()==v['sha256']
a=(p/'sst-cap.rs').read_text(); original=Path(m['preimages']['clipboard']['path']).read_text(); original=original[original.index('async fn literal_paste_workload'):original.index('#[semio_framework_async_macros::async_test]\nasync fn mounted_paste_replaces_shared_text_with_typed_literals')].strip(); actual=a[a.index('async fn literal_paste_workload'):a.index('#[semio_framework_async_macros::async_test]\nasync fn baseline')].strip();actual=actual.replace('async fn literal_paste_workload(rows: &str, relay: bool)','async fn literal_paste_workload(rows: &str)').replace(m['fixtureRelative'],'../../../🧪️tests/🧫️fixtures/📋️paste-workload/🔣️.json').replace('let _relay = relay.then(|| mounted_laws::arm_host_lifetime(reopened.1.cx()));\n    mounted_load_archive(&mut reopened, &archive).await;','super::mounted_load_archive(&mut reopened, &archive).await;');assert actual==original
assert (Path(m['target']).parent / m['fixtureRelative']).is_file()
assert 'literal_paste_workload("capacityRows", false)' in a and 'literal_paste_workload("capacityRows", true)' in a
print(json.dumps({'preimages':'ok','exact_workload':'ok','fixture_path':'ok','two_variants':'ok'}))

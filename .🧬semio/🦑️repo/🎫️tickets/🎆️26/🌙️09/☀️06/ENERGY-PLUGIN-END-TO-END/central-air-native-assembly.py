"""🧩 Assemble a detached exact-cut native importer candidate without touching live product files."""
from pathlib import Path
from difflib import unified_diff
HERE=Path(__file__).parent
CUT=Path('/Users/ueli/.l/3f08/c/159c5b290851')
BASE=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any')
root=BASE/'🦀️.rs';old=(CUT/root).read_text();assert Path(root).read_text()==old
anchor='pub(crate) use schedule_decoder::compose_schedule;\n';assert old.count(anchor)==1
modules='''
#[path = "🌬️air/📥️materialize/🦀️.rs"]
mod air_native_materialize;
#[path = "🌬️air/🧾️commit/🦀️.rs"]
mod air_native_commit;
#[path = "🌬️air/🦀️.rs"]
mod air_native_reader;
#[cfg(test)]
#[path = "🌬️air/🧪️tests/🦀️.rs"]
mod air_native_tests;
'''
new=old.replace(anchor,anchor+modules)
old_unit="#[cfg(test)]\n#[path = \"🧪️tests/🔬️unit/🦀️.rs\"]\nmod tests;\n"
assert new.count(old_unit)==1
new=new.replace(old_unit,"")
anchor='    decode_hvac(root, &mut model, &targets, &schedules, &mut diagnostics);\n';assert new.count(anchor)==1
wiring='''    if root.iter().any(|(kind, _)| kind.eq_ignore_ascii_case("AirLoopHVAC")) {
        let subject = objects(root, "AirLoopHVAC").first().map_or("AirLoopHVAC", |(name, _)| *name);
        match air_native_reader::stage(root, &schedules).and_then(|staged| air_native_commit::commit(staged, &mut model)) {
            Ok(ownership) => {
                air_native_commit::remove_owned_notices(&mut diagnostics, &ownership);
                diagnostics.push(notice("epjson.air-system.identity-remapped", "AirLoopHVAC", subject, "The central-air graph was imported with reassigned native identities; foreign node names are not retained.", "Das zentrale Lüftungssystem wurde mit neu vergebenen nativen Identitäten importiert; fremde Knotennamen bleiben nicht erhalten."));
                diagnostics.push(notice("epjson.air-system.approximated", "AirLoopHVAC", subject, "The central-air control and equipment are represented by the native constant-volume model; simulation behavior can differ from EnergyPlus.", "Regelung und Komponenten des zentralen Lüftungssystems werden durch das native Modell mit konstantem Volumenstrom dargestellt; das Simulationsverhalten kann von EnergyPlus abweichen."));
            }
            Err(_) => diagnostics.push(notice("epjson.air-system-unsupported", "AirLoopHVAC", subject, "The central-air graph was not imported because its topology or references are unsupported.", "Das zentrale Lüftungssystem wurde nicht importiert, weil seine Topologie oder Verweise nicht unterstützt werden.")),
        }
    }
'''
new=new.replace(anchor,anchor+wiring)
def diff(a,b,path):return ''.join(unified_diff(a.splitlines(True),b.splitlines(True),fromfile='a/'+str(path),tofile='b/'+str(path)))
patch=diff(old,new,root)
files=[('central-air-native-materialize','central-air-native-admission.rs','🌬️air/📥️materialize/🦀️.rs'),('central-air-native-commit','central-air-native-commit.rs','🌬️air/🧾️commit/🦀️.rs'),('central-air-native-reader','central-air-native-reader.rs','🌬️air/🦀️.rs'),('central-air-native-template','central-air-raw-graph.fixture.json','🌬️air/🔣️.json'),('central-air-native-tests','central-air-native-reader-tests.rs','🌬️air/🧪️tests/🦀️.rs'),('central-air-native-integration','central-air-native-integration.rs','🌬️air/🧪️integration/🦀️.rs'),('central-air-native-test-vectors','central-air-raw-admission.fixture.json','🌬️air/🧪️tests/🧫️cases.json')]
for _,source,dest in files:
 path=BASE/dest;assert not (CUT/path).exists() and len(str(path))<=256
 patch+=''.join(unified_diff([], (HERE/source).read_text().splitlines(True),fromfile='/dev/null',tofile='b/'+str(path)))
manifest=Path('✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/📦️packages/🦀️rust/Cargo.toml')
manifest_old=(CUT/manifest).read_text();assert Path(manifest).read_text()==manifest_old
assert 'name = "central-air-import"' not in manifest_old
manifest_new=manifest_old+"\n[[test]]\nname = \"central-air-import\"\npath = \"../../🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🌬️air/🧪️integration/🦀️.rs\"\n"
manifest_new+="\n[[test]]\nname = \"epjson-import\"\npath = \"../../🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🧪️tests/🔬️unit/🦀️.rs\"\n"
patch+=diff(manifest_old,manifest_new,manifest)
epjson_test=BASE/'🧪️tests/🔬️unit/🦀️.rs'
test_old=(CUT/epjson_test).read_text();assert Path(epjson_test).read_text()==test_old
assert test_old.startswith("use super::*;\nuse crate::export::epjson::encode_model;\n")
test_new="use semio_s_artifact_energy_model_import::epjson::decode_model;\nuse semio_s_artifact_energy_model_export as export;\nuse semio_s_artifact_energy_model_export::epjson::encode_model;\nuse semio_s_plugin_energy_engine_bestest as bestest;\nuse semio_framework_pack_json::{Object, Value};\n"+test_old.split("\n",2)[2]
test_new=test_new.replace("crate::bestest::", "bestest::").replace("crate::export::", "export::")
patch+=diff(test_old,test_new,epjson_test)
(HERE/'central-air-native-assembly.patch').write_text(patch)
print(f'PASS exact cut and {len(files)+3} detached owner/fixture changes')

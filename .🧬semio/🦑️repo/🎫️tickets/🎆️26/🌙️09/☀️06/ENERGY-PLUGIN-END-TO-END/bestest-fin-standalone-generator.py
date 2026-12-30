"""🪟️ Assemble an e4 fin-only patch and independently registered native test."""
from pathlib import Path
import difflib
import os

HERE = Path(__file__).parent
CUT = Path("/Users/ueli/.l/3f08/c/e4eedb829d55")
BASE = Path("✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any")
IMPORT = BASE / "🚪️io/📥️import"
MANIFEST = IMPORT / "📦️packages/🦀️rust/Cargo.toml"
TEST = IMPORT / "🧪️tests/🌬️fin/🦀️.rs"
contents = (HERE / "bestest-fin-native-tests.rs").read_text()
for case in ("630", "930"):
    old = "../../../../../../../../../🧪️tests/🧫️fixtures/🏛️bestest-" + case + "/🔋️model.json"
    new = os.path.relpath(BASE / ("🧪️tests/🧫️fixtures/🏛️bestest-" + case + "/🔋️model.json"), TEST.parent)
    if contents.count(old) != 1: raise ValueError("fixture path anchor")
    contents = contents.replace(old, new)
contents = '''//! 🪟️ Source-bound BESTEST fin exchange laws.
use semio_framework_pack_json::Value;
use semio_s_artifact_energy_model_import::epjson::decode_model;

''' + contents
needle = '''        let decoded = decode_model(&value).expect("import corrected fins");'''
extra = '''        for (field, number) in [
            ("right_depth_as_fraction_of_window_door_width", 0.5),
            ("left_distance_above_top_of_window", 1.0),
            ("left_distance_below_bottom_of_window", 1.0),
            ("right_distance_above_top_of_window", 1.0),
            ("right_distance_below_bottom_of_window", 1.0),
            ("left_tilt_angle_from_window_door", 89.0),
            ("right_tilt_angle_from_window_door", 91.0),
        ] {
            let mut changed = value.clone();
            let fin = changed.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
            fin.insert(field, Value::from(number));
            let rejected = decode_model(&changed).expect("import unrepresentable fin");
            assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"), "{field}");
            assert_eq!(rejected.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().fin_depth_m, 0.0, "{field}");
        }
        let mut overflow = value.clone();
        let fin = overflow.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
        fin.insert("left_depth_as_fraction_of_window_door_width", Value::from(1e308));
        fin.insert("right_depth_as_fraction_of_window_door_width", Value::from(1e308));
        let rejected = decode_model(&overflow).unwrap();
        assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"));
        let mut duplicate = value.clone();
        let fins = duplicate.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap();
        let mut copied = fins.get("East Window Fins").unwrap().clone();
        copied.as_object_mut().unwrap().insert("window_or_door_name", Value::from("EAST WINDOW"));
        fins.insert("Duplicate East Fin", copied);
        let rejected = decode_model(&duplicate).unwrap();
        assert!(rejected.diagnostics.iter().any(|n| n.code.as_str() == "epjson.shading.fin-unsupported"));
        let mut defaults = value.clone();
        let fin = defaults.as_object_mut().unwrap().get_mut("Shading:Fin:Projection").unwrap().as_object_mut().unwrap().get_mut("East Window Fins").unwrap().as_object_mut().unwrap();
        fin.remove("left_tilt_angle_from_window_door");
        fin.remove("right_tilt_angle_from_window_door");
        let accepted = decode_model(&defaults).unwrap();
        assert!((accepted.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().fin_depth_m - 1.0).abs() < 1e-10);
'''

if contents.count(needle) != 1: raise ValueError("test anchor")
contents = contents.replace(needle, extra + needle)
original = (CUT / MANIFEST).read_text()
updated = original + '\n[[test]]\nname = "bestest-fin"\npath = "../../🧪️tests/🌬️fin/🦀️.rs"\n'
delta = list(difflib.unified_diff(original.splitlines(keepends=True), updated.splitlines(keepends=True), fromfile="a/"+str(MANIFEST), tofile="b/"+str(MANIFEST)))
delta += list(difflib.unified_diff([], contents.splitlines(keepends=True), fromfile="/dev/null", tofile="b/"+str(TEST)))
(HERE / "bestest-fin-standalone-test.patch").write_text("".join(delta))
(HERE / "bestest-fin-standalone-tests.rs").write_text(contents)
print("PASS standalone test target and fixture paths prepared")

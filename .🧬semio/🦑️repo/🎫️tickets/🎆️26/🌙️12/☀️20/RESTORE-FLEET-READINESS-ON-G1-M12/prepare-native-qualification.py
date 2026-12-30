from difflib import unified_diff
from hashlib import sha256
import json
from pathlib import Path
import re

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
source = {}
original = {}

def contents(name):
    if name not in source:
        original[name] = (Path.cwd() / name).read_bytes().decode()
        source[name] = original[name]
    return source[name]

def apply_layer(filename, manifest=None):
    if manifest:
        for name, digest in json.loads((generated / manifest).read_text()).items():
            assert sha256(contents(name).encode()).hexdigest() == digest, name
    patch = (generated / filename).read_text().splitlines(keepends=True)
    location = 0
    while location < len(patch):
        assert patch[location].startswith("--- a/"), patch[location]
        name = patch[location][6:].rstrip("\n")
        assert patch[location+1] == f"+++ b/{name}\n"
        location += 2
        old = contents(name).splitlines(keepends=True)
        changed = []
        cursor = 0
        while location < len(patch) and patch[location].startswith("@@ "):
            header = re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", patch[location])
            assert header
            start = int(header[1]) - 1
            previous = start
            output_lines = 0
            assert cursor <= start
            changed.extend(old[cursor:start])
            location += 1
            while location < len(patch) and not patch[location].startswith(("@@ ", "--- a/")):
                line = patch[location]
                marker, text = line[0], line[1:]
                assert marker in " +-"
                if marker in " -":
                    assert old[previous] == text, (name, previous, old[previous], text)
                    previous += 1
                if marker in " +":
                    changed.append(text)
                    output_lines += 1
                location += 1
            assert previous - start == int(header[2] or 1)
            assert output_lines == int(header[4] or 1)
            cursor = previous
        changed.extend(old[cursor:])
        source[name] = "".join(changed)

def replace(name, before, after):
    contents(name)
    assert source[name].count(before) == 1, (name, before)
    source[name] = source[name].replace(before, after, 1)

apply_layer("native-readiness-selfcheck.patch", "native-readiness-selfcheck-base.json")
apply_layer("native-readiness-attestation-layer.patch", "native-readiness-attestation-layer-base.json")
apply_layer("native-gate-evidence.patch")
root = "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
module = root + "/🔁️replica"
supervise = module + "/🏃️daemon/🛟️supervise/🦀️.rs"
tests = module + "/🏃️daemon/🛟️supervise/🧪️tests/🦀️.rs"
publication = module + "/🔄️native/📤️publication/🦀️.rs"

replace(supervise, 'Ok(record["digest"].as_str().map(str::to_owned))',
        'Ok(record["digest"].as_str().filter(|value| value.len() == 64 && value.bytes().all(|byte| byte.is_ascii_digit() || (b\'a\'..=b\'f\').contains(&byte))).map(str::to_owned))')
replace(supervise, 'fn native_readiness_attested(record: &Value) -> bool { record["nativeReadinessPolicy"].as_u64() == Some(1) }',
        'fn native_readiness_attested(record: &Value) -> bool { record["version"].as_f64() == Some(1.0) && record["nativeReadinessPolicy"].as_f64() == Some(1.0) }')

before=contents(tests)
source[tests]=before.replace(r'{\"ok\":true,\"nativeReadinessPolicy\":1',r'{\"version\":1,\"ok\":true,\"nativeReadinessPolicy\":1')
assert source[tests] != before
replace(tests, '''    assert!(native_readiness_attested(&json!({"nativeReadinessPolicy": 1})));
    for value in [Value::Null, json!(false), json!("1"), json!(0), json!(2), json!(1.0)] {
        assert!(!native_readiness_attested(&json!({"nativeReadinessPolicy": value})));
    }
    assert!(!native_readiness_attested(&json!({})));''',
'''    assert!(native_readiness_attested(&json!({"version": 1, "nativeReadinessPolicy": 1})));
    assert!(native_readiness_attested(&json!({"version": 1, "nativeReadinessPolicy": 1.0})));
    for value in [Value::Null, json!(false), json!("1"), json!(0), json!(2)] {
        assert!(!native_readiness_attested(&json!({"version": 1, "nativeReadinessPolicy": value})));
    }
    assert!(!native_readiness_attested(&json!({"nativeReadinessPolicy": 1})));
    assert!(!native_readiness_attested(&json!({"version": 1})));''')
replace(tests, '''        (r#"{"ok":true,"nativeReadinessPolicy":1,"digest":null}"#, 0, true),
        (r#"{"ok":true,"digest":null}"#, 0, false),
        (r#"{"ok":true,"nativeReadinessPolicy":0}"#, 0, false),
        (r#"{"ok":true,"nativeReadinessPolicy":"1"}"#, 0, false),
        (r#"{"ok":false,"nativeReadinessPolicy":1,"error":"refused"}"#, 1, false),''',
'''        (r#"{"version":1,"ok":true,"nativeReadinessPolicy":1,"digest":null}"#, 0, true),
        (r#"{"ok":true,"nativeReadinessPolicy":1,"digest":null}"#, 0, false),
        (r#"{"version":1,"ok":true,"digest":null}"#, 0, false),
        (r#"{"version":1,"ok":true,"nativeReadinessPolicy":0}"#, 0, false),
        (r#"{"version":1,"ok":true,"nativeReadinessPolicy":"1"}"#, 0, false),
        (r#"{"version":1,"ok":false,"nativeReadinessPolicy":1,"error":"refused"}"#, 1, false),''')
replace(publication, '''        if let (Some(wanted), Some(found)) = (&record.source_digest, &digest) {
            if wanted != found {
                return Err(format!("self-check: the binary was built from {} and not from {} of its record", found.get(..12).unwrap_or(found), &wanted[..12]));
            }
        }''',
'''        if let Some(wanted) = record.source_digest.as_deref() {
            if digest.as_deref() != Some(wanted) {
                let found = digest.as_deref().map(|value| value.get(..12).unwrap_or(value)).unwrap_or("no source digest");
                return Err(format!("self-check: the binary reported {} instead of {} from its record", found, &wanted[..12]));
            }
        }''')

schema_name = root + "/🛡️resilience/🧬️schema/🔣️.json"
compiled = json.loads(source[schema_name])
assert compiled["definitions"]["SelfCheck"]["properties"]["nativeReadinessPolicy"] == {"type":"integer","const":1}
(generated/"native-selfcheck-candidate-schema.json").write_text(json.dumps(compiled,ensure_ascii=False))
merged="".join("".join(unified_diff(original[name].splitlines(keepends=True),source[name].splitlines(keepends=True),f"a/{name}",f"b/{name}")) for name in sorted(source) if original[name]!=source[name])
(generated/"native-qualification-combined.patch").write_text(merged)
(generated/"native-qualification-combined-base.json").write_text(json.dumps({name:sha256(text.encode()).hexdigest() for name,text in sorted(original.items())},ensure_ascii=False,indent=2)+"\n")
print(len(source),"combined files",sha256(merged.encode()).hexdigest())

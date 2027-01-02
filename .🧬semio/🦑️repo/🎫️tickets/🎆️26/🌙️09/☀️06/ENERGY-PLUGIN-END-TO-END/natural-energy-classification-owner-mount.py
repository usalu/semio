from pathlib import Path
import hashlib, os, re, sys, tomllib

root = Path.cwd()
ticket = root / ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/ENERGY-PLUGIN-END-TO-END"
bridge = root / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧬️original/🌉️bridge"
entry, classifier = bridge / "🦀️.rs", bridge / "🗂️classification/🦀️.rs"
owner, law = bridge / "🗂️classification/🔗️original.rs", bridge / "🧪️tests/🔗️original.rs"
manifest = bridge / "📦️packages/🦀️rust/Cargo.toml"
locks = [root / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/Cargo.lock", root / "✏️s/Cargo.lock"]
pins = {
    entry: "937b1d4e0820f8e06de67923b6e299b513f2feabb51a9c78a27b17ee2b6e3e73",
    classifier: "a530fd76b46297d3c6a040efd7076db5c3274b0ffef9f499f8af3578565e7210",
    manifest: "77ef90398dd39a6db3484bb44a19c3f6b92855c52205acc091748537ee5dd4ef",
    locks[0]: "f167d0c1b0570aa9b5ee47938055365ff864e1f237d23839bcae2ffc94850761",
    locks[1]: "dca4870f87cf74891dd508fb4e427869073873b234fc8880cf86ede251e87ed0",
    ticket / "natural-energy-classification-owner-stage.rs": "0d5ff791b0c27bf397570b31b0d802535a4d9b72b6e4738d3e53ccd500881a1c",
    ticket / "natural-energy-classification-owner-law.rs": "413959eabebc3c2c471578c93d391b005803441da3435221ee75c68e9d3c9d4a",
}
original = {p: p.read_bytes() for p in pins}
for p, data in original.items():
    assert hashlib.sha256(data).hexdigest() == pins[p], f"preimage changed: {p}"
assert not owner.exists() and not law.exists()
assert max(len(str(p)) for p in (owner, law)) <= 256
changes = {}
changes[entry] = original[entry] + b'\n#[path = "\xf0\x9f\x97\x82\xef\xb8\x8fclassification/\xf0\x9f\x94\x97\xef\xb8\x8foriginal.rs"]\npub mod original_classification;\n#[cfg(test)]\n#[path = "\xf0\x9f\xa7\xaa\xef\xb8\x8ftests/\xf0\x9f\x94\x97\xef\xb8\x8foriginal.rs"]\nmod original_classification_law;\n'
text = original[classifier].decode()
before = "#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum EnergyJsonFormat"
assert text.count(before) == 1
changes[classifier] = text.replace(before, "#[derive(Clone,Copy,Debug,PartialEq,Eq,semio_framework_value::RetireOwned)]\npub enum EnergyJsonFormat").encode()
changes[owner] = original[ticket / "natural-energy-classification-owner-stage.rs"]
changes[law] = original[ticket / "natural-energy-classification-owner-law.rs"]
text = original[manifest].decode()
assert text.count("[dependencies]") == 1 and "[dev-dependencies]" not in text
job_decode = root / "🧰️framework/🔨️modules/🧵️job/⏱️context/🛬️decode/📦️packages/🦀️rust"
json_output = root / "🧰️framework/🔨️modules/🎒️pack/🔤️json/📥️decode/🧳️receiving/🫴️unique/📦️packages/🦀️rust"
test_caller = root / "🧰️framework/🔨️modules/🧵️job/⏱️context/🧪️testing/🎟️caller/📦️packages/🦀️rust"
for p in (job_decode, json_output, test_caller): assert (p / "Cargo.toml").is_file()
relative = lambda p: os.path.relpath(p, manifest.parent)
production = '\n'.join(['semio-framework-job = { workspace = true }', f'semio-framework-job-native-decode = {{ path = "{relative(job_decode)}" }}', f'semio-framework-pack-json-output-receiving = {{ path = "{relative(json_output)}" }}'])
dev = '\n'.join(['[dev-dependencies]', f'semio-framework-job-testing-caller = {{ path = "{relative(test_caller)}" }}', 'semio-framework-pack-json = { workspace = true }', 'serde_json = { workspace = true }'])
text = text.replace("[dependencies]\n", "[dependencies]\n" + production + "\n") + "\n" + dev + "\n"
tomllib.loads(text)
changes[manifest] = text.encode()
added = {"semio-framework-job", "semio-framework-job-native-decode", "semio-framework-job-testing-caller", "semio-framework-pack-json", "semio-framework-pack-json-output-receiving", "serde_json"}
for path in locks:
    text = original[path].decode()
    data = tomllib.loads(text)
    for name in added:
        assert sum(p["name"] == name for p in data["package"]) == 1, (path, name)
    pattern = r'(?ms)(\[\[package\]\]\nname = "semio-s-artifact-energy-model-snapshot-bridge"\nversion = "[^"]+"\ndependencies = \[\n)(.*?)(\]\n)'
    matches = list(re.finditer(pattern, text))
    assert len(matches) == 1
    match = matches[0]
    existing = re.findall(r'^ "([^"]+)",$', match.group(2), flags=re.M)
    assert len(existing) == 4 and not added.intersection(existing)
    body = "".join(f' "{name}",\n' for name in sorted(set(existing) | added))
    changes[path] = (text[:match.start(2)] + body + text[match.end(2):]).encode()
    assert len(tomllib.loads(changes[path].decode())["package"]) == len(data["package"])
for path, data in changes.items(): print(hashlib.sha256(data).hexdigest(), len(data), path.relative_to(root))
if "--apply" in sys.argv:
    for path in pins:
        assert path.read_bytes() == original[path], f"concurrent change: {path}"
    assert not owner.exists() and not law.exists()
    for path, data in changes.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(data)

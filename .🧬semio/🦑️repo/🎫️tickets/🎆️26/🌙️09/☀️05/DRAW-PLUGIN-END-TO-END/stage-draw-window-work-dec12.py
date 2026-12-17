"""⛽ Carry the typed window Store's current Work receipt through erased dispatch."""

import hashlib
import json
import zipfile
from pathlib import Path

generated = Path(__file__).parent / "🗑️generated"
plugin = "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/"
unit = plugin + "🧵️instance/🧾️typed-operations/📥️staging/📬️publication/📬️typed-operation-unit/🦀️.rs"
members = plugin + "🧵️instance/🪢️members/📥️staging/🧾️typed-operation-results/🦀️.rs"
registry = plugin + "🪟️window/🎚️config/🧭️owner-registry/🦀️.rs"
owner = plugin + "🪟️window/🎚️config/🗄️store-owners/🦀️.rs"
tests = plugin + "🧪️tests/♻️publication-retirement-authority/🦀️.rs"

with zipfile.ZipFile(generated / "draw-release-verification-dec12.zip") as release:
    release_bases = json.loads(release.read("stage.json"))["bases"]
with zipfile.ZipFile(generated / "draw-mounted-editor-metadata-overlay-dec12.zip") as archive:
    assert hashlib.sha256(archive.read("tree/" + unit)).hexdigest() == "af6b0682c7fcdfc38b172334b3f02e4a775a63a4d760fe9074307df31caeeeb9"
    assert hashlib.sha256(archive.read("tree/" + members)).hexdigest() == "0c74c10197aafacd07311c7a303d37fa05f20c20944bb2befd78e75f96883da3"
    original = {path: archive.read("tree/" + path) for path in (unit, members)}
    bodies = {path: body.decode().replace("\r\n", "\n") for path, body in original.items()}
    bases = {path: release_bases[path] for path in bodies}
for path, digest in (
    (registry, "2542032aee55d6a8bd7a6eaf76388be8ad59e2b1b2b4921b58833b00868a5725"),
    (owner, "5fba8e523df74da430dd88c7e248193cace98af36757221f4e0093243648989b"),
):
    source = Path(path).read_bytes()
    assert hashlib.sha256(source).hexdigest() == digest
    bases[path] = digest
    original[path] = source
    bodies[path] = source.decode().replace("\r\n", "\n")

with zipfile.ZipFile(generated / "draw-cut-and-window-peer-dec12.zip") as capture:
    evidence = json.loads(capture.read("manifest.json"))
    assert not any(row["path"] == tests for row in evidence["matches"])
    bases[tests] = evidence["entries"][tests]["sha256"]
    original[tests] = capture.read("peer/" + bases[tests])
    assert hashlib.sha256(original[tests]).hexdigest() == bases[tests]
    peer_test = original[tests].decode().replace("\r\n", "\n")
local_test = Path(tests).read_bytes()
assert hashlib.sha256(local_test).hexdigest() == "cb64f5f2775d7f46a0c00ff66c2a097a8ab2482c09cd67c5f8eafcc9c4fba9f5"
local_test = local_test.decode().replace("\r\n", "\n")
import difflib
comparison = [line for line in difflib.ndiff(peer_test.splitlines(), local_test.splitlines())
              if line.startswith(("- ", "+ "))]
assert len(comparison) == 6 and all("reserved_producer" in line for line in comparison)
assert local_test.replace("reserved_host_observer:None,", "") == peer_test
bodies[tests] = local_test


def replace(path, old, new, count=1):
    """✍️ Apply only the expected donor fragments."""
    assert bodies[path].count(old) == count, (path, old)
    bodies[path] = bodies[path].replace(old, new)


before = "semio_plugin_instance_stores::components::tree_range"
after = "semio_plugin_instance_stores::stores_components::tree_range"
replace(unit, before, after)
replace(members, before, after, count=2)

result = "Result<store::os_store::one_item_publication::ArtifactStoreOneItemAdvance, Fault>"
replace(owner, "-> " + result, "-> (" + result + ", u64)", count=2)
replace(registry, "-> " + result, "-> (" + result + ", u64)")
query = """        self.owners.get_mut(publication.window_kind_id()).ok_or_else(|| Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.owner"), "window config publication lost its registered concrete window owner"))?.advance(publication, body, grant, turn_ceiling, receiving)"""
replace(registry, query, """        let Some(owner) = self.owners.get_mut(publication.window_kind_id()) else {
            return (Err(Fault::new(FaultOrigin::Framework, FaultCode::new("window-config.owner"), "window config publication lost its registered concrete window owner")), 0);
        };
        owner.advance(publication, body, grant, turn_ceiling, receiving)""")

signature = next(line for line in bodies[owner].splitlines() if "fn advance(" in line and line.endswith(" {"))
start, end = bodies[owner].split(signature, 1)
body, rest = end.split("\n    }\n\n    fn refresh_demands", 1)
body = body.strip("\n")
before_work = "        if publication.publication.as_ref().is_some_and(|owner|owner.phase()"
assert body.count(before_work) == 1
body = body.replace(before_work, "        work = batch.last_turn_work();\n" + before_work)
wrapped = "\n        let mut work = 0;\n        let result = (|| {\n" + "\n".join("    " + line for line in body.splitlines()) + "\n        })();\n        (result, work)"
bodies[owner] = start + signature + wrapped + "\n    }\n\n    fn refresh_demands" + rest

replace(unit,
        "let result=stores.window_config_store.advance(publication.as_mut(),",
        "let (result,work)=stores.window_config_store.advance(publication.as_mut(),")
replace(unit,
        "turn_ceiling, receiving).map_err(|error|OriginalPublicationAdvanceFailure::Primary(error.into()));(result,publication.last_turn_work(),true)",
        "turn_ceiling, receiving);(result.map_err(|error|OriginalPublicationAdvanceFailure::Primary(error.into())),work,true)")
replace(tests,
        'let advance = advance.expect("original window Store step").expect("superseding window config advances");',
        'let (advance, work) = advance.expect("original window Store step");\n'
        '                    cx.consume_fuel(work);\n'
        '                    let advance = advance.expect("superseding window config advances");')

identity = "draw-window-work-r2-dec12"
manifest = dict(version=1, id=identity, lane="agent",
                title="Carry Exact Window Config Work Through Draw Dispatch", bases=bases, deletes=[])
destination = generated / f"{identity}.zip"
with zipfile.ZipFile(destination, "x") as archive:
    for member, data in {"stage.json": json.dumps(manifest, ensure_ascii=False),
                         **{"tree/" + name: body.replace("\n", "\r\n") if b"\r\n" in original[name] else body
                            for name, body in bodies.items()}}.items():
        archive.writestr(zipfile.ZipInfo(member), data.encode(), compress_type=zipfile.ZIP_DEFLATED)
print(hashlib.sha256(destination.read_bytes()).hexdigest())

"""📦 Compose paid page lookups with the mounted lane and its original retirement."""

import hashlib
import json
import zipfile
from pathlib import Path

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
base = generated / "draw-mounted-scene-closure-direct-close-dec12.zip"
assert hashlib.sha256(base.read_bytes()).hexdigest() == "3f157240fe4f75ded9d1b8c2c36486e8bd820c18759d737ba3a97c8866fdf483"
with zipfile.ZipFile(base) as archive:
    files = {path: archive.read(path) for path in archive.namelist()}
path = next(name for name in files if name.endswith("/📦owned-lane/🦀️.rs")).removeprefix("tree/")
baseline = files["tree/" + path]
assert hashlib.sha256(baseline).hexdigest() == "73236f2798640743b8ee603062ab443731d0122fe5bfb4ac1712e8f53ba547cc"
with zipfile.ZipFile(generated / "draw-editor-full-peer-dec12.zip") as archive:
    evidence = json.loads(archive.read("manifest.json"))
    row = max((r for r in evidence["matches"] if r["path"] == path), key=lambda r: r["hlc"])
    peer = row["sha256"]
    assert peer == "7daab6399003873b11c952bd8a6ca313c6132050aaed0295bc9d203cecec3b8c"
    original = archive.read("peer/" + peer)
    assert hashlib.sha256(original).hexdigest() == peer

body = baseline.decode()
body = body.replace("use semio_plugin::ScenePageSource;\n", "")
marker = "fn segment_end("
start = body.index(marker)
end = body.index("impl OwnedLane", start)
body = body[:start] + """fn segment_target(length: usize, start: usize) -> usize {
    start.saturating_add(WINDOW_RESOURCE_MAX_BYTES.saturating_sub(3)).min(length)
}
""" + body[end:]
body = body.replace("build==0||minimum==0||lane.len()", "build==0||minimum==0||lane.is_empty()||lane.len()")
body = body.replace("let Some(end) = segment_end(&lane, 0) else { return Err((lane, segments)); };",
                    "let end = segment_target(lane.len(), 0);")
start = body.index(" /// ▶️ Pays at most")
end = body.index(" pub fn rebind(", start)
body = body[:start] + "    /// 🧾 Funds page lookup, bounded digest folds and segment publication.\n" + (
    ticket / "draw-owned-lane-peer-work-dec12.rs"
).read_text() + body[end:]

tests = original.decode().split("#[cfg(test)]\n", 1)[1]
tests = tests.replace("MIN_SEGMENT_BYTES", "(WINDOW_RESOURCE_MAX_BYTES - 3)").replace("SEGMENT_BYTES", "WINDOW_RESOURCE_MAX_BYTES")
tests = tests.replace("fn digest_and_boundaries_are_funded_and_identity_bound()",
                      "fn mounted_activation_hydration_lane_digests_are_funded_and_identity_bound()")
tests = tests.replace("while !short.ready(){assert!(short.step(identity(),9,32,grant()).result.is_ok());}",
                      """let denied=short.step(identity(),9,1,grant());assert_eq!(denied.work,0);
  while !short.ready(){let step=short.step(identity(),9,16,grant());assert!(step.result.is_ok());assert!(step.work>0&&step.work<=16);}""")
tests = tests.replace("while !lane.ready(){let turn=lane.step(identity(),9,1024,grant());assert!(turn.result.is_ok());}",
                      """let mut depth=grant();depth.maximum_depth=1;
  assert_eq!(lane.step(identity(),9,1024,depth).work,0);
  while !lane.ready(){let turn=lane.step(identity(),9,1024,grant());assert!(turn.result.is_ok());assert!(turn.work>0&&turn.work<=1024);}""")

tests = tests.rstrip().removesuffix("}") + '\n #[test]\n fn mounted_activation_hydration_lane_matches_portable_fixture(){\n  let path=std::env::var("DRAW_OWNED_LANE_CASES").unwrap();\n  let fixture:serde_json::Value=serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();\n  for case in fixture.as_array().unwrap(){\n   let input="a".repeat(case["prefixA"].as_u64().unwrap() as usize)+case["suffix"].as_str().unwrap();\n   let expected=case["segments"].as_array().unwrap();\n   let count=input.len().div_ceil(WINDOW_RESOURCE_MAX_BYTES-3);\n   let mut lane=OwnedLane::admit(identity(),9,SceneLaneBytes::try_from_slice(input.as_bytes()).unwrap(),Vec::with_capacity(count),grant()).ok().unwrap().0;\n   for _ in 0..input.len()+1 {\n    if lane.ready(){break}\n    let turn=lane.step(identity(),9,1024,grant());\n    assert!(turn.result.is_ok()&&turn.work>0&&turn.work<=1024);\n   }\n   let view=lane.view(identity(),9).unwrap();\n   assert_eq!(format!("{:016x}",view.digest),case["digest"].as_str().unwrap());\n   assert_eq!(view.segments.len(),expected.len());\n   let mut start=0;\n   for (segment,want) in view.segments.iter().zip(expected){\n    assert_eq!(segment.start(),start);\n    assert_eq!(segment.end(),want["end"].as_u64().unwrap() as usize);\n    assert!(input.is_char_boundary(segment.end()));\n    assert_eq!(format!("{:016x}",segment.digest()),want["digest"].as_str().unwrap());\n    start=segment.end();\n   }\n   assert_eq!(start,input.len());\n  }\n }\n' + "}\n"

for suffix, candidate in (("draw-owned-lane-peer-work-test-r3-dec12", body + "\n#[cfg(test)]\n" + tests),):
    stage = dict(files)
    manifest = json.loads(stage["stage.json"])
    manifest["id"] = suffix
    manifest["title"] = "Compose Draw Mounted Lane Work with Peer Identity Tests"
    manifest["bases"][path] = peer
    stage["stage.json"] = json.dumps(manifest, ensure_ascii=False).encode()
    stage["tree/" + path] = candidate.encode()
    destination = generated / f"{suffix}.zip"
    with zipfile.ZipFile(destination, "x") as archive:
        for name, value in stage.items():
            archive.writestr(zipfile.ZipInfo(name), value, compress_type=zipfile.ZIP_DEFLATED)
    print(suffix, hashlib.sha256(destination.read_bytes()).hexdigest())

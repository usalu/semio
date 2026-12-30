"""🚧 Reconcile a held daemon turn onto the exact peer engine without consuming its work."""

import difflib
import hashlib
import json
from pathlib import Path
import runpy

HERE = Path(__file__).parent
GENERATED = HERE / "🗑️generated"
BASE = "2b49fe8546a82a103bdde14714926dbf04da32235dac92772e8586d555d29eed"
REL = ("🧰️framework/🛍️products/🦑️repo/🔨️modules/"
       "🤝️shared-worktree/🔁️replica/🏃️daemon/🦀️.rs")
BLOBS = Path("/Volumes/semio-store/v1/blobs")
HELD = "semio_framework_replica_engine_base::publication_held"


def revise(source):
    """🔒 Keep held write work pending while allowing the peer's existing follow scheduling."""
    def change(before, after):
        nonlocal source
        if source.count(before) != 1:
            raise ValueError(f"daemon anchor not unique: {before[:80]}")
        source = source.replace(before, after, 1)
    change("pub fn run(options: &Options, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<Exit, String> {\n",
           """fn latch_publication_hold(worktree: &Path) -> Result<bool, String> {
    let marker = semio_framework_replica_engine_base::publication_marker(worktree);
    let mut fence = semio_framework_replica_lock::publication_fence::FileFence::new(worktree);
    semio_framework_replica_lock::publication_fence::at_owner_turn_boundary(&mut fence, marker)
        .map_err(|error| format!("publication hold latch failed: {error}"))?;
    Ok(semio_framework_replica_engine_base::publication_held(worktree))
}

pub fn run(options: &Options, cancelled: &dyn Fn() -> bool, emit: &mut dyn FnMut(Value)) -> Result<Exit, String> {
""")
    change("    let settings = Settings { worktree: worktree.clone(),",
           "    if let Err(error) = latch_publication_hold(&worktree) { guard.release(); return Err(error); }\n"
           "    let settings = Settings { worktree: worktree.clone(),")
    change("    while end < paths.len() && (end == cursor || more()) {\n        let next",
           f"    while end < paths.len() && (end == cursor || more()) {{\n"
           f"        if {HELD}(&replica.settings.worktree) {{ break; }}\n        let next")
    change("        match replica.publish_new_paths(&paths[end..next]) { Ok(done) => { published += done.published; end = next; } Err(error) => return (end, published, Some(error)) }",
           "        match replica.publish_new_paths(&paths[end..next]) {\n"
           "            Ok(done) => {\n"
           "                published += done.published;\n"
           f"                if {HELD}(&replica.settings.worktree) {{ break; }}\n"
           "                end = next;\n"
           "            }\n"
           "            Err(error) => return (end, published, Some(error)),\n"
           "        }")
    change("        published_for = 0;\n        let now = wall_ms();",
           "        published_for = 0;\n        let source_held = latch_publication_hold(&worktree)?;\n        let now = wall_ms();")
    change("        if !working || resumed {", "        if source_held || !working || resumed {")
    change("        if !replica.probation_breaches.is_empty() {", "        if !source_held && !replica.probation_breaches.is_empty() {")
    change("            if walk.is_none() && now >= clock.walk {", "            if !source_held && walk.is_none() && now >= clock.walk {")
    change("            if let Some(run) = walk.as_mut() {\n                if !run.scanned {",
           "            if let Some(run) = walk.as_mut().filter(|_| !source_held) {\n                if !run.scanned {")
    change("                let holding = replica.receive_only && publish_skipped(",
           "                let holding = source_held || replica.receive_only && publish_skipped(")
    change("                if watching && now >= clock.git {", "                if !source_held && watching && now >= clock.git {")
    change("if !synced { Held } else", "if !synced || source_held { Held } else")
    change("fleet.tick(replica, now, synced && complete, tree.epoch())", "fleet.tick(replica, now, synced && !source_held && complete, tree.epoch())")
    change("    if supervision.restarting() && flushes_on_restart(store_ok, synced, retired) {",
           f"    if supervision.restarting() && !{HELD}(&worktree) && flushes_on_restart(store_ok, synced, retired) {{")
    return source


def main():
    """📐 Emit and strictly reconstruct the review patch without writing the fleet tree."""
    with (BLOBS / BASE[:2] / BASE).open("rb") as stream:
        raw = stream.read(180001)
    if len(raw) > 180000 or hashlib.sha256(raw).hexdigest() != BASE:
        raise ValueError("the retained peer source changed or exceeded its bound")
    source = raw.decode("utf-8")
    revised = revise(source)
    parts = list(difflib.unified_diff(source.splitlines(keepends=True), revised.splitlines(keepends=True), "a/" + REL, "b/" + REL))
    helper = runpy.run_path(str(HERE / "native-hold-stage.py"))
    if helper["apply"](source, parts[2:]) != revised:
        raise ValueError("strict diff reconstruction differs")
    patch = "".join(parts).encode()
    report = {"baseSha256": BASE, "revisedSha256": hashlib.sha256(revised.encode()).hexdigest(),
              "patchSha256": hashlib.sha256(patch).hexdigest()}
    with (GENERATED / "native-daemon-hold-peer.patch").open("xb") as file:
        file.write(patch)
    with (GENERATED / "native-daemon-hold-peer-base.json").open("x", encoding="utf-8") as file:
        json.dump(report, file, indent=1)
    print(json.dumps(report))


if __name__ == "__main__":
    main()

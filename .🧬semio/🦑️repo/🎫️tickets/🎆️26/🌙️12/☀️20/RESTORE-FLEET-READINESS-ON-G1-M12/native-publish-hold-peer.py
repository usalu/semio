"""🛡️ Reconcile held publish-round guards onto an exact retained fleet publisher."""

import difflib
import hashlib
import json
from pathlib import Path
import runpy

HERE = Path(__file__).parent
GENERATED = HERE / "🗑️generated"
BASE = "32685c90154b13d187e6c10d76a5390dc15821c73d83d61d050f1a438ef3c98c"
REL = ("🧰️framework/🛍️products/🦑️repo/🔨️modules/"
       "🤝️shared-worktree/🔁️replica/🔄️engine-refresh/📮️publish/🦀️.rs")
BLOBS = Path("/Volumes/semio-store/v1/blobs")
HELD = "semio_framework_replica_engine_base::publication_held(&self.settings.worktree)"


def revise(source):
    """🔒 Keep held rounds unjudged or retryable without consuming their paths."""
    def change(before, after):
        nonlocal source
        if source.count(before) != 1:
            raise ValueError(f"publisher anchor not unique: {before[:80]}")
        source = source.replace(before, after, 1)
    change("pub struct Round { left: Vec<String>,", "pub struct Round { judged: bool, left: Vec<String>,")
    change("impl Publish for Replica {\n", """fn held_report(paths: &[String]) -> Report {
    Report { left: paths.to_vec(), retry: paths.to_vec(), ..Report::default() }
}

impl Publish for Replica {
""")
    change("        if self.publish_blocked() { return Ok(Report::default()); }\n        let paths = self.walk_paths",
           f"        if {HELD} || self.publish_blocked() {{ return Ok(Report::default()); }}\n        let paths = self.walk_paths")
    change("        if rebasing && report.retry.iter().all(|path| self.unappliable(path))",
           f"        if !{HELD} && rebasing && report.retry.iter().all(|path| self.unappliable(path))")
    change("    fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {\n        let mut round",
           f"    fn publish_paths(&mut self, paths: &[String]) -> Result<Report, Error> {{\n        if {HELD} {{ return Ok(held_report(paths)); }}\n        let mut round")
    change("    fn judge_round(&mut self, paths: Vec<String>) -> Result<Round, Error> {\n        let mut cache",
           f"    fn judge_round(&mut self, paths: Vec<String>) -> Result<Round, Error> {{\n"
           f"        if {HELD} {{\n"
           "            return Ok(Round { judged: false, left: paths, burst: HashMap::new(), stamps: HashMap::new(), cache: Cache::default() });\n"
           "        }\n        let mut cache")
    change("        Ok(Round { left: paths, burst, stamps, cache })", "        Ok(Round { judged: true, left: paths, burst, stamps, cache })")
    change("    fn publish_slice(&mut self, round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {\n        let paths",
           f"    fn publish_slice(&mut self, round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {{\n"
           f"        if {HELD} {{ return Ok(held_report(&round.left)); }}\n"
           "        if !round.judged {\n"
           "            *round = self.judge_round(round.left.clone())?;\n"
           "            if !round.judged { return Ok(held_report(&round.left)); }\n"
           "        }\n        let paths")
    change("    fn publish_new_paths(&mut self, paths: &[String]) -> Result<Report, Error> {\n        let fresh",
           f"    fn publish_new_paths(&mut self, paths: &[String]) -> Result<Report, Error> {{\n"
           f"        if {HELD} {{ return Ok(held_report(paths)); }}\n        let fresh")
    change("    fn publish_pass(&mut self, paths: &[String], round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {\n        let started",
           f"    fn publish_pass(&mut self, paths: &[String], round: &mut Round, slice: Option<Duration>) -> Result<Report, Error> {{\n"
           f"        if {HELD} {{ return Ok(held_report(paths)); }}\n        let started")
    change("    fn publish_reasserted(&mut self) -> Result<(), Error> {\n        let Ok(text)",
           f"    fn publish_reasserted(&mut self) -> Result<(), Error> {{\n"
           f"        if {HELD} {{ return Ok(()); }}\n        let Ok(text)")
    return source


def main():
    """📐 Produce a pinned review diff, leaving the accepted original publisher untouched."""
    path = BLOBS / BASE[:2] / BASE
    with path.open("rb") as stream:
        raw = stream.read(180001)
    if len(raw) > 180000 or hashlib.sha256(raw).hexdigest() != BASE:
        raise ValueError("the retained peer source changed or exceeded its bound")
    source = raw.decode("utf-8")
    revised = revise(source)
    parts = list(difflib.unified_diff(source.splitlines(keepends=True), revised.splitlines(keepends=True), "a/" + REL, "b/" + REL))
    helper = runpy.run_path(str(HERE / "native-hold-stage.py"))
    if helper["apply"](source, parts[2:]) != revised:
        raise ValueError("strict independent diff reconstruction differs")
    patch = "".join(parts).encode()
    report = {"baseSha256": BASE, "revisedSha256": hashlib.sha256(revised.encode()).hexdigest(),
              "patchSha256": hashlib.sha256(patch).hexdigest()}
    with (GENERATED / "native-publish-hold-peer.patch").open("xb") as file:
        file.write(patch)
    with (GENERATED / "native-publish-hold-peer-base.json").open("x", encoding="utf-8") as file:
        json.dump(report, file, indent=1)
    print(json.dumps(report))


if __name__ == "__main__":
    main()

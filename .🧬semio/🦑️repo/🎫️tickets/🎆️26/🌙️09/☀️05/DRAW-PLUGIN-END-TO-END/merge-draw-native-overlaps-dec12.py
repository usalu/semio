"""🔧 Preserve local native changes while integrating three Draw release paths."""

import hashlib
import json
from pathlib import Path
import subprocess
import sys
import tempfile
import zipfile


def digest(body):
    return hashlib.sha256(body).hexdigest()


def replace_once(body, old, new):
    assert body.count(old) == 1, old
    return body.replace(old, new, 1)


def block(body, start, end):
    first = body.index(start)
    return body[first:body.index(end, first + len(start))]


def merge_play(staged, base, local, scratch):
    anchor = b"impl ArtifactEditor for DrawingPlayApp {\n"
    start = b"    fn operation_progress_scope()"
    end = b"    fn completion_retirement_demand("
    addition = block(staged, start, end)
    original_picker = block(local, b"    fn build_original_picker_job(", end)
    reduced = replace_once(staged, addition, b"")
    inputs = [scratch / name for name in ("local", "base", "staged")]
    for path, body in zip(inputs, (local, base, reduced)):
        path.write_bytes(body)
    command = ["/usr/bin/diff3", "-m"]
    merged = subprocess.run(command + list(map(str, inputs)), capture_output=True, check=True).stdout
    reverse = subprocess.run(command + [str(inputs[2]), str(inputs[1]), str(inputs[0])], capture_output=True, check=True).stdout
    assert merged == reverse and original_picker in merged
    return replace_once(merged, anchor, anchor + addition)


def merge_catalog(staged, local):
    start = b"struct DrawingLayersRangeProof;"
    end = b"pub(super) fn drawing_bounded_proofs()"
    declaration = block(staged, start, end)
    local = replace_once(local, end, declaration + end)
    anchor = b"        .chain(DrawingExportProofs::bounded_first_step_tool_proofs())\n"
    chain = b"        .chain(DrawingLayersRangeProof::bounded_first_step_tool_proofs())\n"
    assert anchor + chain in staged
    return replace_once(local, anchor, anchor + chain)


def merge_registry(staged, local):
    old_enum_end = b"    Interaction,\n}"
    start = b"    Interaction,\n"
    end = b"\n\n"
    enum_tail = block(staged, start, end)
    extension = block(staged, b"impl ArtifactToolPublicationLane {", b"\n\n#[")
    merged = replace_once(local, old_enum_end, enum_tail + b"\n\n" + extension)
    old = b"(lanes.contains(&ArtifactToolPublicationLane::HostOnly) && lanes.len() != 1)"
    new = b"(lanes.len() != 1 && lanes.iter().any(|lane| lane.is_exclusive()))"
    assert new in staged
    return replace_once(merged, old, new)


def main():
    stage, scope, output = map(Path, sys.argv[1:])
    targets = ("🔏️proof-catalogs/", "🖥️play-app/", "🧾️bounded-proof-and-factory-registry/")
    with zipfile.ZipFile(stage) as stage_zip, zipfile.ZipFile(scope) as scope_zip:
        s = json.loads(stage_zip.read("stage.json"))
        m = json.loads(scope_zip.read("manifest.json"))
        latest = dict(m["entries"])
        for event in sorted(m["matches"], key=lambda row: row["hlc"]):
            latest[event["path"]] = event
        with tempfile.TemporaryDirectory(dir=output.parent) as scratch, zipfile.ZipFile(output, "x", zipfile.ZIP_DEFLATED) as result:
            proof = {}
            for index, (path, base_sha) in enumerate(sorted(s["bases"].items())):
                if not any(target in path for target in targets):
                    continue
                base = scope_zip.read(f"peer/{base_sha}")
                local = scope_zip.read(f"live/{index}")
                staged = stage_zip.read(f"tree/{path}")
                assert digest(base) == base_sha and digest(local) == m["live"][path]
                assert base_sha == latest[path]["sha256"]
                assert Path(path).read_bytes() == local
                if targets[0] in path:
                    merged = merge_catalog(staged, local)
                elif targets[1] in path:
                    merged = merge_play(staged, base, local, Path(scratch))
                else:
                    merged = merge_registry(staged, local)
                result.writestr(f"tree/{path}", merged)
                proof[path] = dict(base=base_sha, live=digest(local), staged=digest(staged), merged=digest(merged))
            assert len(proof) == len(targets)
            result.writestr("manifest.json", json.dumps(proof, ensure_ascii=False))
    with zipfile.ZipFile(output) as result:
        assert result.testzip() is None
    print(digest(output.read_bytes()), len(proof))


if __name__ == "__main__":
    main()

"""📑 Measure a definition query with opaque assets and a positive source file."""
import hashlib, json, os, subprocess, sys, tempfile, time
from pathlib import Path

ticket = Path(__file__).parent
before, after = map(Path, sys.argv[1:3])
with tempfile.TemporaryDirectory(prefix="opaque-", dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as directory:
    root = Path(directory)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    (root / "probe.ts").write_text("export function namedFunction() {}\n")
    for index in range(8):
        with (root / f"texture{index}.opaque").open("wb") as stream:
            stream.truncate(8*1024*1024)
    output = None
    samples = []
    for index in range(6):
        order = (before,after) if index % 2 == 0 else (after,before)
        for actor in order:
            start = time.monotonic()
            result = subprocess.run([actor, "--lang=en", "--repo", root, "--json", "tree", "monorepo", "--only-definition"], cwd=root, capture_output=True, check=True, timeout=30)
            samples.append({"actor":actor.parent.name,"ms":round((time.monotonic()-start)*1000,2)})
            assert b"namedFunction" in result.stdout
            if output is None: output = result.stdout
            assert output == result.stdout
    report = {"sha256":hashlib.sha256(output).hexdigest(),"opaqueBytes":8*8*1024*1024,"samples":samples}
    (ticket/"🗑️generated/routes/tree-opaque-inputs.json").write_text(json.dumps(report,indent=2))
    print(report)

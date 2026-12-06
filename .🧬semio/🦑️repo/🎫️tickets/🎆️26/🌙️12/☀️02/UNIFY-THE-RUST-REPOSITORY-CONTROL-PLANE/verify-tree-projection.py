"""🌲 Compare ordered public output after moving Rust tree nodes during projection."""
from pathlib import Path
import hashlib, json, os, subprocess, sys, tempfile, time

ticket = Path(__file__).parent
before, after = (Path(arg).resolve() for arg in sys.argv[1:3])
commands = [
    ["list", "--only-file", "--sorted", "--limit=12"],
    ["tree", "monorepo", "--only-section", "--only-definition"],
    ["tree", "monorepo", "namedFunction", "--only-definition"],
    ["tree", "monorepo", "zzzzzzzzzzmissing"],
    ["query", "namedFunction"],
    ["list", "--no-folder", "--limit=7"],
]
reports = []
with tempfile.TemporaryDirectory(prefix="proj-", dir=os.environ["SEMIO_TEST_ARTIFACT_DIR"]) as temporary:
    root = Path(temporary)
    (root / ".🧬semio/🦑️repo").mkdir(parents=True)
    (root / "📋️project.json").write_text("{}")
    (root / "package.json").write_text('{"workspaces":[]}')
    for branch in range(3):
        folder = root
        for depth in range(6):
            folder /= f"p{branch}{depth}"
            folder.mkdir()
            for number in range(3):
                (folder / f"part{number}.ts").write_text("// #region 🔖️Group\nexport function namedFunction() {}\n// #endregion 🔖️Group\n")
    for args in commands:
        samples = []
        for binary in (before, after):
            started = time.monotonic()
            result = subprocess.run([binary, "--lang=en", "--repo", root, "--json", *args], cwd=root, capture_output=True, timeout=60, check=True)
            samples.append((result.stdout, round((time.monotonic()-started)*1000, 2)))
        body = samples[0][0]
        assert body == samples[1][0] and body.strip(), args
        if args[0] == "query" or "--only-definition" in args:
            assert b"namedFunction" in body or b"namedfunction" in body.lower(), args
        if "--limit=12" in args:
            assert len(body.splitlines()) == 12, (args, body[:300])
        reports.append({"args":args,"bytes":len(body),"sha256":hashlib.sha256(body).hexdigest(),"ms":[item[1] for item in samples]})
out = ticket / "🗑️generated/routes/tree-projection-matched.json"
out.write_text(json.dumps({"before":str(before),"after":str(after),"cases":reports}, indent=2))
print(out)

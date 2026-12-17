"""🧬 Select the changed authored source owned by the follow-on release checks."""
from hashlib import file_digest
import json
from pathlib import Path
import sys

ticket = Path(__file__).parent.resolve()
baseline = Path(sys.argv[1]).resolve(strict=True)
baseline_index = json.loads(baseline.read_text()) if baseline.is_file() else None
workspace = Path.cwd()
repo = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/")
framework = Path("🧰️framework/🔨️modules")
book = repo / "📚️library"
entry = repo / "⌨️cli/🧭️repo-cli"
build = book / "🏗️build"
caching = book / "⚡️caching"
budget = caching / "💾️storage/🔒️enforcement/📦️budget"
unit_cache = caching / "🦀️cargo/🗃️unit-cache"
scopes = (
    entry / "🏃️script-runtime",
    build / "🏡️resident/🔐️consent/🚧️blocked",
    build / "🧹️cache-gc/📋️status/🎬️tasks",
    build / "🔧️tools/🐙️semio",
    build / "⚙️operations",
    build / "🧩️units/🐹️go/🪆️suite-port",
    build / "🧩️units/⌨️command/🚏️plan",
    build / "📸️snapshot/🧊️frozen",
    build / "🗄️cas/🫂️holders",
    build / "🗄️cas/🧹️collector",
    book / "🧪️testing/🐹️go-plan",
    budget / "📥️opening/🏪️store/🔒️custody",
    budget / "📥️opening/🏪️store/🟦️.ts",
    unit_cache / "📜️script.ts",
    unit_cache / "💾️store",
    unit_cache / "🧬️schema",
    unit_cache / "🧪️tests",
    framework / "🏃️process/🏗️build/📸️checkout-snapshot",
    framework / "🏃️process/🏗️build/📜️run-record",
    repo / "🔌️mcp/🧪️tests/🧫️fixtures/🏗️build-surface.json",
    Path("Cargo.lock"),
    Path("go.work"),
)
optional = (Path("go.work.sum"),)

def digest(path):
    if path.is_file() and not path.is_symlink():
        with path.open("rb") as stream:
            return file_digest(stream, "sha256").hexdigest()
    return None

active = set(json.loads((ticket / "post-q6-source-selection.json").read_text()))
for item in (*scopes, *optional):
    path = workspace / item
    if item in scopes:
        assert path.exists(), item
    contents = path.rglob("*") if path.is_dir() else (path,)
    for file in contents:
        if file.suffix not in {".rs", ".ts", ".json", ".toml", ".lock", ".work", ".sum"}:
            continue
        relative = file.relative_to(workspace)
        observed = digest(file)
        if observed is not None and observed != (baseline_index.get(relative.as_posix()) if baseline_index is not None else digest(baseline / relative)):
            active.add(relative.as_posix())
active.add("go.work")
assert all(len(str(workspace / path).encode("utf-16-le")) // 2 <= 256 for path in active)
for path in active:
    assert digest(workspace / path) is not None, path
print(json.dumps(sorted(active), ensure_ascii=False))

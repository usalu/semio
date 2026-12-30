"""Check the shared receipt reader against a filesystem fixture."""

from pathlib import Path
from shutil import rmtree
from subprocess import run
from tempfile import mkdtemp

ticket = Path(__file__).parent.resolve()
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📥️caller/🎯️flow-task/📬️receipt/📁️record/🟦️.ts").resolve()
generated = ticket / "🗑️generated"
generated.mkdir(exist_ok=True)
fixture = Path(mkdtemp(prefix="receipt-", dir=generated))
root = fixture / "s" / "cut"
root.mkdir(parents=True)
lock = root.with_name("cut.lock")
lock.mkdir()
holder = "a" * 32
receipt = lock / (holder + ".json")
payload = b'{"version":1}'
receipt.write_bytes(payload)
symlink = lock / "link"
symlink.symlink_to(receipt)
code = """
const assert = (await import("node:assert/strict")).default;
const [source, root, holder, file, link, expected] = process.argv.slice(1);
const api = await import(source);
assert.equal(api.siteRecordLocationV1(root, holder, "", ".json").path, file);
assert.equal(api.readSiteRecordV1(file, expected.length).bytes.toString(), expected);
assert.throws(() => api.readSiteRecordV1(file, expected.length - 1), /bounded/);
assert.throws(() => api.readSiteRecordV1(link, expected.length), /bounded/);
assert.throws(() => api.siteRecordLocationV1(root, "../escape", "", ".json"), /lane/);
console.log("Receipt bounded read, size limit, symlink, and holder cases passed.");
"""
try:
    run(["repo", "tools", "exec", "--light", "bun", "--", "-e", code, str(source), str(root), holder, str(receipt), str(symlink), payload.decode()], check=True)
finally:
    rmtree(fixture)
    if not any(generated.iterdir()):
        generated.rmdir()

"""🔁 Verify retry after one published asset and no manifest, in disposable ticket output."""
import hashlib
import importlib.util
import tempfile
from pathlib import Path

ticket = Path(__file__).parent
spec = importlib.util.spec_from_file_location("pages_installer", ticket / "make-site.py")
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
generated = ticket / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="pages-retry-check-", dir=generated) as scratch:
    root = Path(scratch)
    source, target = root / "source", root / "checkout"
    source.mkdir()
    (target / ".git").mkdir(parents=True)
    (source / "assets").mkdir()
    (source / "index.html").write_text('<html><script src="/assets/a.js"></script></html>', encoding="utf-8")
    (source / "assets/a.js").write_bytes(b"first asset\n")
    (source / "assets/b.js").write_bytes(b"second asset\n")
    first = module.plan(source, target, "pdf.example.com")
    artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained = first
    assert "assets/a.js" in changed and not (target / module.MANIFEST).exists()
    simulated = root / "staged-asset"
    simulated.write_bytes(artifacts["assets/a.js"].read_bytes())
    (target / "assets").mkdir()
    simulated.replace(target / "assets/a.js")
    retry = module.plan(source, target, "pdf.example.com")
    artifacts, inline, sizes, wanted, changed, obsolete, originals, old_manifest, retained = retry
    assert "assets/a.js" not in changed
    module.install(target, artifacts, inline, wanted, changed, obsolete, originals, old_manifest, retained)
    assert (target / module.MANIFEST).is_file()
    expected = {"assets/a.js": b"first asset\n", "assets/b.js": b"second asset\n", "index.html": (source / "index.html").read_bytes(), "404.html": (source / "index.html").read_bytes(), "CNAME": b"pdf.example.com\n", ".nojekyll": b""}
    assert set(expected) == set(wanted)
    for name, content in expected.items():
        assert hashlib.sha256((target / name).read_bytes()).digest() == hashlib.sha256(content).digest(), name
    for name, digest in wanted.items():
        assert hashlib.sha256((target / name).read_bytes()).hexdigest() == digest, name
    assert set(module.read_manifest(target)[0]) == set(wanted)
    print(f"same-candidate retry: {len(wanted)} exact SHA-256 files; manifest committed")

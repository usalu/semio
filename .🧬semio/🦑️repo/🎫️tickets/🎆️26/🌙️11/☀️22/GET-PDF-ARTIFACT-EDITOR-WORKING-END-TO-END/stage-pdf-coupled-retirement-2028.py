from pathlib import Path
import difflib
import hashlib
import json
import os
import sys


def digest(contents):
    return hashlib.sha256(contents).hexdigest()


def prepare(ticket):
    generated = ticket / "🗑️generated"
    stage = generated / "s"
    tree = stage / "tree"
    framework = Path("🧰️framework/🔨️modules/🌱️value/📸️snapshot/👁️read/🪜️staging/🦀️.rs")
    product = next(tree.rglob("🪜️staging.rs")).relative_to(tree)
    old_framework = framework.read_text()
    historical = " fn retirement_seed(self)->Self::RetirementCursor{StagingCursor{staging:self,base:None,source:None}}"
    current = " fn retirement_seed(self)->Self::RetirementCursor{self.retirement_seed_with_output(None)}"
    boundary = "#[doc(hidden)]\npub struct StagingCursor"
    adapter = """impl<T:RetireOwned+Sync,A:RetireOwned+Sync+OriginalSourceProjection<T>> OriginalSourceStaging<T,A>{
 /// ♻️ Keeps the live publication destination with its admission during controlled retirement.
 pub fn retirement_seed_with_output(self,source:Option<RetainedCloneSource<T,A>>)->StagingCursor<T,A>{
  StagingCursor{staging:self,base:None,source}
 }
}
"""
    assert old_framework.count(historical) == 1 and old_framework.count(boundary) == 1
    framework_text = old_framework.replace(historical, current).replace(boundary, adapter + boundary)
    old_product = (tree / product).read_text()
    assert digest(old_product.encode()) == "530e65ae812c46e5932a8f54250435b77484511f9d1031a8442f5879816afd51"
    root = "#[derive(semio_framework_value::RetireOwned)]\npub(super) struct SourceStaging"
    assert old_product.count(root) == 1
    product_text = old_product.replace(root, "pub(super) struct SourceStaging")
    marker = "impl SourceStaging {"
    retirement = """impl semio_framework_value::retirement::RetireOwned for SourceStaging {
    type RetirementCursor = <Staging as semio_framework_value::retirement::RetireOwned>::RetirementCursor;

    fn retirement_seed(self) -> Self::RetirementCursor {
        self.staging.retirement_seed_with_output(self.source)
    }

    fn retirement_birth_bytes(&self) -> Option<usize> { Some(size_of::<Self::RetirementCursor>()) }

    fn controlled_retirement_supported() -> bool { true }
}

"""
    test = """
#[cfg(test)]
#[test]
fn pdf_source_cancel_between_publication_turns_retires_output() {
    use semio_plugin::{__job::{Generation, OperationId}, artifact_app_laws::OriginalWorkFixture};
    let snapshot = Arc::new(PdfSnapshot::default());
    let grant = OriginalWorkFixture::stock();
    let mut fixture = OriginalWorkFixture::with_source(OperationId(984), Generation(17), grant, || Some(1), u64::MAX, 1 << 20);
    let mut staging = fixture.turn(grant, |cx| SourceStaging::admit(&snapshot, cx)).unwrap().expect("admitted Source staging");
    for _ in 0..512 {
        if staging.source.as_ref().is_some_and(Source::publication_pending) { break; }
        assert!(!fixture.turn(grant, |cx| staging.step(&snapshot, cx)).unwrap(), "the pending publication shell is observable before settlement");
    }
    assert!(staging.source.as_ref().is_some_and(Source::publication_pending));
    assert!(!staging.ready());
    fixture.cancel().cancel_now();
    fixture.retire_owned(staging, grant);
    fixture.finish();
    assert_eq!(Arc::strong_count(&snapshot), 1);
}
"""
    assert product_text.count(marker) == 1
    product_text = product_text.replace(marker, retirement + marker) + test
    changes = [(framework, old_framework, framework_text, True), (product, old_product, product_text, False)]
    for path, _, _, _ in changes:
        for folder in (tree, stage / "base"):
            assert len(str((folder / path).absolute()).encode("utf-16-le")) // 2 <= 256
    return generated, stage, changes


def write(ticket, apply=False):
    generated, stage, changes = prepare(ticket)
    manifest = stage / "stage.json"
    baseline = manifest.read_bytes()
    meta = json.loads(baseline)
    delta = []
    for path, old, updated, tracked in changes:
        name = path.as_posix()
        if tracked:
            assert name not in meta["bases"] and not (stage / "tree" / path).exists()
            meta["bases"][name] = digest(old.encode())
        delta.extend(difflib.unified_diff(old.splitlines(True), updated.splitlines(True), fromfile=name, tofile=name))
    patch = generated / "pdf-source-coupled-retirement-2028.patch"
    if patch.exists():
        assert patch.read_text() == "".join(delta)
    else:
        with patch.open("x") as handle:
            handle.writelines(delta)
    if not apply:
        for index, (_, _, updated, _) in enumerate(changes):
            path = generated / f"pdf-coupled-retirement-{index}.rs"
            if path.exists():
                assert path.read_text() == updated
            else:
                with path.open("x") as handle:
                    handle.write(updated)
        return
    run = Path(".cache/f/runs/20261213T202516410Z-40709-z37au5/run.json")
    assert json.loads(run.read_text())["state"] in ("finished", "failed", "cancelled")
    for path, old, updated, tracked in changes:
        target = stage / "tree" / path
        assert (path if tracked else target).read_text() == old
        if tracked:
            base = stage / "base" / path
            base.parent.mkdir(parents=True, exist_ok=True)
            with base.open("x") as handle:
                handle.write(old)
        target.parent.mkdir(parents=True, exist_ok=True)
        temporary = target.with_suffix(".next")
        with temporary.open("x") as handle:
            handle.write(updated)
        os.replace(temporary, target)
        print(path, digest(updated.encode()))
    assert manifest.read_bytes() == baseline
    temporary = manifest.with_suffix(".next")
    with temporary.open("x") as handle:
        handle.write(json.dumps(meta, ensure_ascii=False, indent=1) + "\n")
    os.replace(temporary, manifest)


if __name__ == "__main__":
    write(Path(sys.argv[1]), sys.argv[2:] == ["--apply-to-isolated-stage"])

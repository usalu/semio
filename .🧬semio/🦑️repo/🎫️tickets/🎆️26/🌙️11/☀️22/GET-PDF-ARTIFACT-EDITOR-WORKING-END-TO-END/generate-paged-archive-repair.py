from pathlib import Path
import difflib
import hashlib
import sys

ticket = Path(__file__).parent
repo = Path.cwd()
overlay = Path(sys.argv[1])
generated = ticket / "🗑️generated"
app = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🔌️plugin-app-impl/🦀️.rs")
test = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/📦️archive/🛬️ingress/🧪️tests/🔁️reopen-law/🦀️.rs")
integration = Path("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧪️tests/🧪️history-label-reload/🦀️.rs")
old = '        let load = ActiveDocumentArchiveLoad::new_paged(operation, archive.take().expect("checked verified archive pages"), history);\n'
new = '        let load = ActiveDocumentArchiveLoad::new_paged(operation, archive.take().expect("checked verified archive pages").into_pages(), Vec::new(), true, history);\n'
test_case = '''\n#[test]
fn verified_folder_ingress_rejects_member_frame() {
    let mut archive = frame(b"parent", b"history");
    *archive.last_mut().unwrap() = 1;
    let limits = DocumentArchiveIngressLimits { archive_bytes: archive.len(), pack_bytes: 6, spr_bytes: 7 };
    let seal = semio_framework_hash::Sha256::digest(&archive);
    assert_eq!(reopen(&archive, seal, limits, None, None), Outcome::Refused);
}
'''
integration_case = '''\n#[semio_framework_async_macros::async_test]
async fn paged_folder_archive_reopens_same_document() {
    let mut caller = semio_plugin_testing_caller::OriginalFixtureCaller::admit().expect("original caller admission");
    let mut context = caller.context();
    let cx = &mut context;
    let mut app = open(&fixture(), "author").await;
    let document = app.stores.store.envelope().id.clone();
    let before = app.document_pack().await.expect("current document pack");
    artifact_app_laws::load_paged_document(&mut app, &before, &mut artifact_app_laws::fixture_identity(), cx).await.expect("verified memberless folder load");
    assert_eq!(app.stores.store.envelope().id, document);
    let after = app.document_pack().await.expect("reopened document pack");
    assert_eq!(after.pack, before.pack);
    artifact_app_laws::close_registered_fixture_app(&mut app, artifact_app_laws::fixture_mounted_policy(), cx).expect("fixture closes");
    let fuel = cx.fuel_remaining();
    drop(context);
    caller.retire(fuel).expect("original caller closes");
}
'''
for path, modify, output in [
    (app, lambda text: text.replace(old, new, 1) if text.count(old) == 1 else None, "paged-archive-call-1928.patch"),
    (test, lambda text: text + test_case, "paged-archive-member-test-1928.patch"),
    (integration, lambda text: text + integration_case, "paged-archive-reopen-test-1930.patch"),
]:
    source = (repo / path).read_bytes()
    assert source == (overlay / path).read_bytes(), f"live and held base differ: {path}"
    before = source.decode()
    after = modify(before)
    assert after is not None and after != before
    stage_path = (generated / "s" / path).absolute()
    units = len(str(stage_path).encode("utf-16-le")) // 2
    assert units <= 256, (path, units)
    diff = difflib.unified_diff(before.splitlines(keepends=True), after.splitlines(keepends=True), fromfile=str(path), tofile=str(path))
    (generated / output).write_text("".join(diff))
    print(f"{output}: base={hashlib.sha256(source).hexdigest()} stage_utf16={units}")

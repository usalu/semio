"""📇️ The gateway laws of the head written after a load: adds them to the live history quick tests; rerunnable, `--check`."""
import pathlib, sys

path = pathlib.Path("/Users/ueli/Documents/semio/🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/🏠️workspace/🧪️tests/🔬️quick/🕰️artifact-history/🦀️.rs")
text = path.read_text()
if "a_document_without_a_head_gets_one_after_its_first_load" in text:
    print("applied already")
    raise SystemExit
head = """    fn open() -> Self {
        use semio_os_mcp_foundation::audit::ClientInfo;
        let root = semio_os_store_test_support::tempdir().expect("tempdir");
        let workspace"""
split = """    fn open() -> Self {
        let law = Self::open_at(semio_os_store_test_support::tempdir().expect("tempdir"));
        let kind = law.workspace.installed_artifact_kinds().expect("kinds").into_iter().find(|kind| kind.plugin_id == "note").expect("note kind");
        law.workspace.create_plugin_artifact(Self::ARTIFACT, &kind, None, &semio_os_mcp_port::channel_port::ActivationScope::detached()).expect("create");
        law
    }

    /// 🔁️ A new gateway on the same folder, holding no guest and no memory of what an earlier one could not build.
    fn reopened(self) -> Self {
        let Self { _root, workspace, actions, .. } = self;
        drop((actions, workspace));
        Self::open_at(_root)
    }

    /// 🕳️ A gateway whose stored document has one edit and no head: its only head read trapped.
    fn without_head() -> Self {
        let law = Self::open();
        law.probe.trap_next_reads(1);
        law.commit(law.prepare(20), "head-less");
        law.until("trapped", |law| law.probe.drops() == 1);
        law.reopened()
    }

    fn open_at(root: semio_os_store_test_support::TempDir) -> Self {
        use semio_os_mcp_foundation::audit::ClientInfo;
        let workspace"""
assert text.count(head) == 1, ("open", text.count(head))
start = text.index(head)
end = text.index("\n    fn exchange(&self, command: AppCommand)", start)
body = text[start:end]
creation = body[body.index("        let kind = workspace.installed_artifact_kinds()"):body.index("        let principal = AgentPrincipal")]
body = body.replace(head, split).replace(creation, "")
text = text[:start] + body + text[end:]
laws = """/// 📇️ A stored document without a head has one after its first load, although nothing was saved.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_document_without_a_head_gets_one_after_its_first_load() {
    let law = HeadLaw::without_head();
    let loaded = law.state();
    law.until("read the head", |law| law.probe.reads() == 1);
    law.stays_quiet();
    assert_eq!(law.state(), loaded);
    let again = law.reopened();
    assert_eq!(again.state(), loaded);
    again.stays_quiet();
    assert_eq!(again.probe.reads(), 0, "the stored head is current, so no other one is read");
}

/// 🔒️ A folder that may not be written gets no head, and opens all the same.
#[cfg(unix)]
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn a_read_only_folder_gets_no_head() {
    use std::os::unix::fs::PermissionsExt as _;
    let law = HeadLaw::without_head();
    let folder = law._root.path().to_path_buf();
    let set = |mode: u32| std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(mode)).expect("folder mode");
    set(0o555);
    let loaded = law.state();
    law.stays_quiet();
    set(0o755);
    assert_eq!(law.probe.reads(), 0);
    assert_eq!(law.state(), loaded);
}

/// 🚧️ A load that opens a transaction postpones its head until the transaction ends.
#[test]
#[ignore = "needs the built `note` component: run with --ignored"]
fn an_open_transaction_postpones_the_head_of_a_load() {
    let law = HeadLaw::without_head();
    let pending = law.prepare(100);
    law.stays_quiet();
    assert_eq!(law.probe.reads(), 0);
    law.commit(pending, "head-after-load");
    law.until("read the head", |law| law.probe.reads() >= 1);
}

"""
marker = "/// 🪤️ A guest that traps inside the background head read loses nothing"
assert text.count(marker) == 1, ("marker", text.count(marker))
text = text.replace(marker, laws + marker)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
path.write_text(text)
print("applied")

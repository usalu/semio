"""Adds the first-screen wiring to the dashboard's own new files. Run once after "install captured", before apply.py. Without a target nothing is written: `--check` (the default) only reads, `--apply` writes the live tree, `--root DIR` patches the copy of the tree in DIR."""
import argparse, pathlib

parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--root", type=pathlib.Path, metavar="DIR")
args = parser.parse_args()
ROOT = args.root.resolve() if args.root else next(p for p in pathlib.Path(__file__).resolve().parents if (p / "🧰️framework").is_dir())
if not (ROOT / "🧰️framework").is_dir():
    parser.error("--root holds no copy of the tree / --root enthält keine Kopie des Baums")
pending = {}


def read(path):
    return pending[path] if path in pending else path.read_text(encoding="utf-8")

T = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard/🖥️terminal"


def edit(path, old, new):
    text = read(path)
    if new in text:
        return
    assert text.count(old) == 1, (str(path), old[:80])
    pending[path] = text.replace(old, new)


b = T / "🚧️blockers-view/🦀️.rs"
edit(b, "fn unresolved(blocker", """/// 🙋️ The id and summary of every blocker that still waits for a person's decision.
pub fn awaiting(blockers: &[Blocker]) -> Vec<(String, String)> { blockers.iter().filter(|blocker| matches!(blocker.status, Status::Open)).map(|blocker| (blocker.id.clone(), blocker.summary.clone())).collect() }

fn unresolved(blocker""")

v = T / "🧭️views/🦀️.rs"
edit(v, """impl Dashboard {
    /// 🔌️ A Builds body""", """/// 🔭️ What the overview says first: the runs of this machine and the blockers that wait for a decision.
#[derive(Default)]
pub struct Glance { work: Option<read::Reader>, blockers: Option<blockers::Reader>, snapshot: Option<work::Snapshot>, needs: Vec<work::Need>, pub revision: u64 }

impl Dashboard {
    /// 🔭️ Starts the first screen's readers; the interactive view calls it once, a source that cannot start leaves its part out.
    pub fn start_glance(&mut self) {
        let wake = || { let waker = self.waker.clone(); move || { if let Some(waker) = &waker { waker.wake(); } } };
        self.glance.work = read::Reader::start(&self.root, wake()).ok();
        self.glance.blockers = blockers::Reader::start(&self.root, wake()).ok();
    }

    /// 🧪️ Gives the overview its first rows without readers.
    #[cfg(feature = "testkit")]
    pub fn feed_glance(&mut self, tui: &mut Tui, snapshot: work::Snapshot, needs: Vec<work::Need>) {
        self.glance = Glance { snapshot: Some(snapshot), needs, revision: self.glance.revision + 1, ..Glance::default() };
        self.refresh_panes(tui);
    }

    fn poll_glance(&mut self) -> bool {
        let mut changed = false;
        while let Some(update) = self.glance.work.as_ref().and_then(read::Reader::poll) {
            if let read::Update::Snapshot(snapshot) = update { self.glance.snapshot = Some(snapshot); changed = true; }
        }
        while let Some(update) = self.glance.blockers.as_ref().and_then(blockers::Reader::poll) {
            if let blockers::Update::Listing { blockers, .. } = update { self.glance.needs = blockers::awaiting(&blockers).into_iter().map(|(id, text)| work::Need { id, text }).collect(); changed = true; }
        }
        if changed { self.glance.revision += 1; }
        changed
    }

    pub(super) fn glance_rows(&self, width: u16) -> Vec<(String, RowAction)> {
        let Some(snapshot) = &self.glance.snapshot else { return Vec::new() };
        work::glance(snapshot, &self.glance.needs, self.locale.as_str(), width).into_iter().map(|row| (row.text, RowAction::Work(row.act))).collect()
    }

    fn activate_glance(&mut self, tui: &mut Tui, act: work::Act) {
        let kind = if matches!(act, work::Act::Need(_)) { Kind::Blockers } else { Kind::Runs };
        self.show(tui, kind);
        let index = self.focused_index(tui);
        match (&mut self.windows[index].body, act) {
            (Body::Blockers(view), work::Act::Need(id)) => { view.window.open = Some(id); self.refresh_panes(tui); }
            (Body::Runs(view), act @ work::Act::Open(_)) => {
                if view.snapshot.is_none() { view.snapshot = self.glance.snapshot.clone(); }
                self.activate_run_row(tui, index, act);
            }
            _ => {}
        }
    }

    /// 🔌️ A Builds body""")
edit(v, """        let text = self.locale;
        let mut changed = false;""", """        let text = self.locale;
        let mut changed = self.poll_glance();""")
edit(v, """        let root = self.root.clone();
        let Body::Runs(view) = &mut self.windows[index].body else { return };""", """        if matches!(self.windows[index].body, Body::Overview) { return self.activate_glance(tui, act); }
        let root = self.root.clone();
        let Body::Runs(view) = &mut self.windows[index].body else { return };""")

u = T / "🧪️tests/🔬️unit/🧭️views/🦀️.rs"
text = read(u)
if "the_first_screen_says" not in text:
    end = text.rindex("\n}")
    pending[u] = text[:end] + """

    #[test]
    fn the_first_screen_says_what_runs_waits_and_failed_and_opens_each() {
        for language in ["en", "de"] {
            let (mut dashboard, mut tui) = small_view(language);
            dashboard.frame(&mut tui);
            let index = dashboard.focused_index(&tui);
            let need = work::Need { id: "mac-1".into(), text: "capacity wait".into() };
            dashboard.feed_glance(&mut tui, snapshot(), vec![need]);
            dashboard.frame(&mut tui);
            let head = work::message("glance", language, &[("running", "1"), ("needs", "1"), ("failed", "0")]);
            assert_eq!(rows(&dashboard, index)[0], head);
            choose(&mut dashboard, &mut tui, index, |action| matches!(action, RowAction::Work(work::Act::Need(_))));
            assert!(matches!(dashboard.windows[dashboard.focused_index(&tui)].body, Body::Blockers(_)), "{language}");
        }
    }
""" + text[end:]
if args.apply or args.root:
    for path, text in pending.items():
        path.write_text(text, encoding="utf-8")
print(f"first screen {'wired' if args.apply or args.root else 'would be wired'}: {len(pending)} files")

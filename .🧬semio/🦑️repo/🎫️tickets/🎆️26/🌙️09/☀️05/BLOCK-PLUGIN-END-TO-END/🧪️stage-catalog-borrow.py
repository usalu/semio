from pathlib import Path
import difflib
p=Path("✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/➕️add-node-and-brush-part/🦀️.rs")
a=p.read_text();s=a
needle="#[derive(Clone, Copy, Debug, PartialEq, Eq)]\nenum Puzzle5dAddNodeStage"
insert="""#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle5dCatalogMatch { Different, Continue(usize), Equal }

fn puzzle5d_compare_catalog_page(candidate: &str, wanted: &str, offset: usize, page: usize) -> Puzzle5dCatalogMatch {
    if candidate.len() != wanted.len() || offset > candidate.len() { return Puzzle5dCatalogMatch::Different; }
    let end = offset.saturating_add(page).min(candidate.len());
    if candidate.as_bytes()[offset..end] != wanted.as_bytes()[offset..end] { Puzzle5dCatalogMatch::Different }
    else if end == candidate.len() { Puzzle5dCatalogMatch::Equal }
    else { Puzzle5dCatalogMatch::Continue(end) }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️catalog-index.rs"]
mod catalog_index_tests;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Puzzle5dAddNodeStage"""
assert s.count(needle)==1;s=s.replace(needle,insert,1)
needle="    catalog_cursor: usize,\n    representation_cursor: usize,"
assert needle in s;s=s.replace(needle,"    catalog_cursor: usize,\n    catalog_match_offset: usize,\n    representation_cursor: usize,",1)
needle="stage: Puzzle5dAddNodeStage::Catalog, catalog_cursor: 0, representation_cursor: 0,"
assert needle in s;s=s.replace(needle,"stage: Puzzle5dAddNodeStage::Catalog, catalog_cursor: 0, catalog_match_offset: 0, representation_cursor: 0,",1)
needle="    pub fn catalogs(snapshot: &Puzzle5dPlaySnapshot) -> Vec<Value> {"
insert="""    fn catalog_rows(snapshot: &Puzzle5dPlaySnapshot) -> &[crate::standards::v1::subsets::any::schema::kind_catalogs::Puzzle5dCatalogPartKindExtra] {
        let typed = snapshot.typed();
        if typed.kind_catalogs.is_none() { return &[]; }
        typed.kind_catalogs_extra.as_ref().map(|extra| extra.parts.as_slice()).unwrap_or_default()
    }

    pub fn catalogs(snapshot: &Puzzle5dPlaySnapshot) -> Vec<Value> {"""
assert needle in s;s=s.replace(needle,insert,1)
needle="let items = Self::catalogs(snapshot).len().checked_add";assert needle in s;s=s.replace(needle,"let items = Self::catalog_rows(snapshot).len().checked_add",1)
needle="    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<A>>, _cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<A>>, semio_framework_job::OriginalTurnFailure> {\n        let original ="
repl="    fn step(&mut self, input: &semio_plugin::retained_command::ArtifactCommandInputs<'_, EditorApp<A>>, cx: &mut StepContext<'_>) -> Result<semio_plugin::retained_command::ArtifactCommandWorkStep<EditorApp<A>>, semio_framework_job::OriginalTurnFailure> {\n        if self.stage == Puzzle5dAddNodeStage::Catalog { input.snapshot_read.validate_current(input.snapshot, cx)?; }\n        let original ="
assert needle in s;s=s.replace(needle,repl,1)
start=s.index("        let projection = puzzle5d_editor_projection(snapshot);",s.index("impl<A: Puzzle5dEditor> semio_plugin::retained_command::ArtifactCommandWork"))
end=s.index("            Puzzle5dAddNodeStage::Representations => {",start)
repl="""        if self.stage == Puzzle5dAddNodeStage::Catalog {
            let Some(entry) = Self::catalog_rows(snapshot).get(self.catalog_cursor) else {
                self.stage = Puzzle5dAddNodeStage::Grips;
                return Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-add-node-grip", "Reading grip template", "Griffvorlage wird gelesen"));
            };
            let available = cx.fuel_remaining().min(cx.original_total_fuel_remaining()).min(64) as usize;
            if available == 0 || cx.should_yield() {
                return Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-add-node-catalog", "Reading part catalog", "Teilekatalog wird gelesen"));
            }
            let wanted = Self::part_kind(command);
            let before = self.catalog_match_offset;
            let result = puzzle5d_compare_catalog_page(&entry.id, wanted, before, available);
            let examined = if entry.id.len() == wanted.len() { entry.id.len().saturating_sub(before).min(available).max(1) } else { 1 };
            cx.consume_fuel(examined as u64);
            match result {
                Puzzle5dCatalogMatch::Different => { self.catalog_cursor += 1; self.catalog_match_offset = 0; }
                Puzzle5dCatalogMatch::Continue(next) => self.catalog_match_offset = next,
                Puzzle5dCatalogMatch::Equal => { self.catalog_index = Some(self.catalog_cursor); self.catalog_match_offset = 0; self.stage = Puzzle5dAddNodeStage::Representations; }
            }
            return Ok(semio_s_plugin_puzzle_retained::puzzle_progress_step!("puzzle5d-add-node-catalog", "Reading part catalog", "Teilekatalog wird gelesen"));
        }
        let projection = puzzle5d_editor_projection(snapshot);
        let catalogs = Self::catalogs(snapshot);
        match self.stage {
            Puzzle5dAddNodeStage::Catalog => unreachable!("catalog handled before projection"),
"""
s=s[:start]+repl+s[end:]
out=Path(__file__).parent/"🗑️generated/🧩️puzzle5d-catalog-borrow-scan.patch";out.write_text("".join(difflib.unified_diff(a.splitlines(True),s.splitlines(True),fromfile="a/"+str(p),tofile="b/"+str(p))))
import subprocess
q=subprocess.run(["rustup","run","nightly-2026-07-20","rustc","--edition=2024","-Zunpretty=ast-tree","-"],input=s,text=True,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE);assert q.returncode==0,q.stderr
print("guarded candidate and Rust syntax pass",out)

if "--apply" in __import__("sys").argv:
 assert p.read_text()==a, "source changed during preparation"
 p.write_text(s)
 assert p.read_text()==s
 print("candidate applied and read back",p)

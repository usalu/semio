#!/usr/bin/env python3
"""🧵 Stages source-bound, separately funded graph-page reservation turns."""
from hashlib import sha256
from json import loads, dumps
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile
import os

root = Path(__file__).parent / "🗑️generated"
archive = root / "draw-mounted-scene-closure-direct-close-dec12.zip"
assert sha256(archive.read_bytes()).hexdigest() == "3f157240fe4f75ded9d1b8c2c36486e8bd820c18759d737ba3a97c8866fdf483"
with ZipFile(archive) as source:
    files = {name:source.read(name) for name in source.namelist()}
graph = next(name for name in files if name.endswith("/🧭️raster-scope/🗺️graph.rs"))
manifest = next(name for name in files if name.endswith("/🧵️mounted/📦️packages/🦀️rust/Cargo.toml"))
body = files[graph].decode()
def replace(old, new):
    global body
    assert body.count(old) == 1, old[:80]
    body = body.replace(old, new, 1)
replace("pub(super) struct GraphWalk {\n", "pub(super) struct GraphWalk {\n    reservation: SplitReservation,\n")
replace("impl GraphWalk {\n", '''#[derive(Default)]
pub(super) struct SplitReservation {
    header: Option<semio_framework_value_paged_list::PagedListSelectionHeader>,
    selection: Option<semio_framework_value_paged_list::PagedListReservationSelection>,
}
impl SplitReservation {
    pub(super) fn reserve<T>(&mut self, list: &mut semio_framework_value::PagedList<T, { usize::MAX }>, effect: &mut RetainedAllocationEffect<'_>) -> Result<RetainedCloneProgress, ValueError> {
        use semio_framework_value_paged_list::{PagedListSelectionHeader, PagedListReservationSelection};
        let grant = effect.grant();
        if grant.maximum_items == 0 || grant.maximum_depth == 0 { return Ok(Default::default()); }
        if let Some(selected) = self.selection.as_ref() {
            let extra = std::mem::size_of::<Option<PagedListReservationSelection>>();
            let Some(copy) = grant.maximum_copy_bytes.checked_sub(extra) else { return Ok(Default::default()); };
            let child = semio_framework_value::RetainedCloneGrant { maximum_copy_bytes: copy, ..grant };
            let required = selected.reserve_work_demand().checked_add(1).ok_or_else(|| ValueError::invariant("snapshot reservation Work overflow"))?;
            if !semio_framework_value::retained_clone::retained_clone_grant_admits(child, selected.demand()) || effect.remaining_work_units()? < required { return Ok(Default::default()); }
            let outcome = list.reserve_selected(selected, child, required - 1, effect.actual());
            let work = outcome.as_ref().map(|value|value.work).unwrap_or_else(|error|error.work);
            if !effect.performed(work + 1)? { return Err(ValueError::invariant("snapshot reservation exceeded Work")); }
            self.selection = None;
            return match outcome {
                Ok(value) => Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: value.placed_bytes + extra, retained_capacity_bytes: value.allocated_bytes, released_bytes: value.released_allocation_bytes }),
                Err(error) => Err(ValueError::from(error.refusal()).with_retained_progress(RetainedCloneProgress { copied_items: 1, copied_bytes: extra, retained_capacity_bytes: error.allocated_bytes, ..Default::default() })),
            };
        }
        if let Some(header) = self.header.as_ref() {
            let bytes = std::mem::size_of::<Option<PagedListSelectionHeader>>() + std::mem::size_of::<Option<PagedListReservationSelection>>();
            if grant.maximum_copy_bytes < bytes { return Ok(Default::default()); }
            let turn = list.select_reservation_from_header(header, usize::MAX, effect.remaining_work_units()?);
            let work = u64::try_from(turn.work).map_err(|_|ValueError::invariant("snapshot selection Work overflow"))?;
            if !effect.performed(work)? { return Err(ValueError::invariant("snapshot selection exceeded Work")); }
            let Some(selected) = turn.result.map_err(ValueError::from)? else { return Ok(Default::default()); };
            self.header = None; self.selection = Some(selected);
            return Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() });
        }
        let bytes = std::mem::size_of::<Option<PagedListSelectionHeader>>();
        if grant.maximum_copy_bytes < bytes { return Ok(Default::default()); }
        let turn = list.inspect_selection_header(effect.remaining_work_units()?);
        let work = u64::try_from(turn.work).map_err(|_|ValueError::invariant("snapshot header Work overflow"))?;
        if !effect.performed(work)? { return Err(ValueError::invariant("snapshot header exceeded Work")); }
        let Some(header) = turn.result.map_err(ValueError::from)? else { return Ok(Default::default()); };
        self.header = Some(header);
        Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() })
    }
}
impl GraphWalk {
''')
replace("        if let Some(edit) = self.pending.as_ref() {", "        if matches!(self.pending, Some(GraphEdit::Insert(_))) && !shape.rows.has_reserved_slot() { return Ok((false, self.reservation.reserve(&mut shape.rows, effect)?)); }\n        if let Some(edit) = self.pending.as_ref() {")
files[graph] = body.encode()
compiler = next(name for name in files if name.endswith("/🧭️raster-scope/🧵️compiler.rs"))
body = files[compiler].decode()
replace("use super::graph_shape::{", "use super::graph_shape::SplitReservation;\nuse super::graph_shape::{")
replace("pub(super) struct ScopeCompiler {\n", "pub(super) struct ScopeCompiler {\n    node_reservation: SplitReservation,\n")
replace("                let work=if scope.nodes.has_reserved_slot()", "                if !scope.nodes.has_reserved_slot(){return Ok((false,self.node_reservation.reserve(&mut scope.nodes,&mut effect.nested(semio_framework_value::RetainedCloneGrant{maximum_copy_bytes:copy,..g}))?));}\n                let work=if scope.nodes.has_reserved_slot()")
files[compiler] = body.encode()
cargo = files[manifest].decode()
assert "semio-framework-value-paged-list" not in cargo
mount = Path.cwd() / manifest.removeprefix("tree/")
target = Path.cwd() / "🧰️framework/🔨️modules/🌱️value/📋️list/📦️packages/🦀️rust"
relative = os.path.relpath(target, mount.parent)
cargo = cargo.replace("[dependencies]\n", "[dependencies]\nsemio-framework-value-paged-list = { path = " + dumps(relative, ensure_ascii=False) + " }\n", 1)
files[manifest] = cargo.encode()
metadata = loads(files["stage.json"])
metadata["id"] = "draw-raster-graph-reservation-dec12"
metadata["title"] = "Split Mounted Raster Graph Reservation"
files["stage.json"] = dumps(metadata, ensure_ascii=False).encode()
with ZipFile(root / "draw-raster-graph-reservation-dec12.zip", "w", ZIP_DEFLATED) as out:
    for name, content in files.items(): out.writestr(name, content)
print(dumps({"graph":sha256(files[graph]).hexdigest(),"manifest":sha256(files[manifest]).hexdigest()}))

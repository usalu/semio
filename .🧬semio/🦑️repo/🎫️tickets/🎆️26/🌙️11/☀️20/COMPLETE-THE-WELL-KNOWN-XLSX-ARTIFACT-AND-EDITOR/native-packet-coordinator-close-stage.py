from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
live = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b") / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base" / "📋️packet"
out = root / "🗑️generated" / "ingress-payload-close"
entries = []

def edit(source, target, changes):
    prior = source.read_bytes()
    text = prior.decode()
    for before, after in changes:
        assert text.count(before) == 1, (source.name, before, text.count(before))
        text = text.replace(before, after)
    result = text.encode()
    (out / target).write_bytes(result)
    entries.append({"file": target, "preimage": hashlib.sha256(prior).hexdigest(),
                    "candidate": hashlib.sha256(result).hexdigest()})

def prepend(needle, body):
    return needle, body + needle

for filename, owner, list_name in [
    ("coverage_prefix.rs", "CoveragePrefix", "entries"),
    ("row_max.rs", "RowMaxIndex", "nodes"),
]:
    method = f""" /// 📏️ Quotes the selected held scalar, list release or original span return.
 pub(super) fn close_quote(&self)->Result<(RetirementDemand,u64),ValueError>{{
  let fixed=|copy_bytes| RetirementDemand{{copy_bytes,depth:1,..Default::default()}};
  if self.pending.is_some()||self.retired.is_some(){{return Ok((fixed(size_of::<Option<u32>>()),1))}}
  if !self.{list_name}.is_empty(){{return Ok((self.{list_name}.pop_source_demand()?,self.{list_name}.pop_source_work_demand()?))}}
  if !self.{list_name}.terminal_is_empty(){{return Ok((self.{list_name}.next_release_demand()?,1))}}
  Ok((fixed(size_of::<Option<Self>>()+size_of::<Option<IssuedValueSpan<S>>>()),2))
 }}
"""
    native = f"impl<S:OriginalJsonOctetSource> {owner}<S>{{\n"
    add = [(native, native + method)]
    if filename == "coverage_prefix.rs":
        native = "impl<S:OriginalJsonOctetSource> PrefixQuery<S>{\n"
        add.append((native, native + """ /// 📏️ Quotes the retained interval and its packet span.
 pub(super) fn close_quote(&self)->(RetirementDemand,u64){
  (RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IssuedValueSpan<S>>>(),depth:1,..Default::default()},2)
 }
"""))
    edit(live / filename, filename, add)

edit(live / "row_range.rs", "row_range.rs", [
    prepend(" pub(super) fn close(turn:", """ /// 📏️ Quotes the row search cursor and its original span.
 pub(super) fn close_quote(&self)->(RetirementDemand,u64){
  (RetirementDemand{copy_bytes:size_of::<Option<Self>>()+size_of::<Option<IssuedValueSpan<S>>>(),depth:1,..Default::default()},2)
 }
"""),
])

edit(live / "packet_rectangle_count.rs", "packet_rectangle_count.rs", [
    prepend("    /// ♻️ Returns child interval, row cursor and original source", """    /// 📏️ Quotes the next selected interval, row search or original receipt.
    pub(super) fn close_quote(&self) -> (RetirementDemand, u64) {
        if let Some(prefix) = self.prefix.as_ref() { return prefix.close_quote(); }
        if let Some(rows) = self.rows.as_ref() { return rows.close_quote(); }
        let bytes = size_of::<Option<Self>>() + size_of::<Option<IssuedValueSpan<S>>>();
        (RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 2)
    }

"""),
])

edit(live / "coordinator.rs", "coordinator-close.rs", [
    prepend("    /// 🧹 Retires children and the original extent", """    /// 📏️ Quotes the next coordinator retirement while retaining its packet witness.
    pub fn close_quote(&self) -> Result<Option<(RetirementDemand, u64, usize)>, ValueError> {
        let fixed = |copy_bytes, work| (RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, work, 1);
        if let Some(coverage) = self.coverage.as_ref() {
            if !coverage.closing { return Ok(Some(fixed(size_of::<bool>(), 1))); }
            let (demand, work) = if let Some(query) = coverage.query.as_ref() {
                query.close_quote()
            } else if let Some(prefix) = coverage.prefix.as_ref() {
                prefix.close_quote()?
            } else if let Some(tree) = coverage.tree.as_ref() {
                tree.close_quote()?
            } else {
                return Ok(Some(fixed(size_of::<Option<PacketCoverage<S>>>(), 1)));
            };
            return Ok(Some((demand, work, 1)));
        }
        if self.cell.is_some() {
            return Ok(Some(fixed(size_of::<Option<HeldCell<S>>>() + size_of::<Option<IssuedValueSpan<S>>>(), 2)));
        }
        if self.route.is_some() { return Ok(Some(fixed(size_of::<Option<RelativeRoute>>(), 1))); }
        if self.row_lookup.is_some() { return Ok(Some(fixed(size_of::<Option<PacketRowLookup>>(), 1))); }
        if self.stage.is_some() || self.consumer.is_some() { return Ok(None); }
        Ok(Some(fixed(size_of::<Option<Self>>() + size_of::<Option<IssuedValueSpan<S>>>(), 2)))
    }

"""),
])
edit(out / "borrowed-packet.rs", "borrowed-packet-coordinator.rs", [
    ("    if self.coordinator.is_some() { return Ok(None); }", """    if let Some(coordinator) = self.coordinator.as_ref() {
        let Some((demand, work, items)) = coordinator.close_quote()? else { return Ok(None); };
        return self.packet.as_ref().ok_or_else(fault)?.native_child_quote(demand, work, items).map(Some);
    }"""),
])
(out / "coordinator.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)

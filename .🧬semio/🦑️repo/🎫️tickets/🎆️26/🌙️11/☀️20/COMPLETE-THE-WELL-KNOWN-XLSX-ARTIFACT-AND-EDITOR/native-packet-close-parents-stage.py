from pathlib import Path
import hashlib
import json

root = Path(__file__).parent
base = Path("/Users/ueli/.lv/o/3f08/st-agent-fe948b") / "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base"
stage = root / "🗑️generated" / "ingress-payload-close"
entries = []

def edit(path, target, changes):
    source = path.read_bytes()
    text = source.decode()
    for before, after in changes:
        assert text.count(before) == 1, (target, before)
        text = text.replace(before, after)
    candidate = text.encode()
    (stage / target).write_bytes(candidate)
    entries.append({"file": target, "preimage": hashlib.sha256(source).hexdigest(),
                    "candidate": hashlib.sha256(candidate).hexdigest()})

def prepend(needle, body):
    return (needle, body + needle)

edit(base / "📋️packet/accepted-array.rs", "accepted-array.rs", [
    prepend("    /// ♻️ Retires the source-bound declaration", """    /// 📏️ Quotes the declaration and receipt return while both are still resident.
    pub fn close_quote() -> Result<(RetirementDemand, u64, usize), ValueError> {
        let mut demand = VerifiedArrayDeclaration::<S>::demand();
        demand.copy_bytes = demand.copy_bytes.checked_add(size_of::<Option<Self>>()).ok_or_else(invalid)?;
        Ok((demand, 3, 1))
    }

"""),
    ("""            let mut d = VerifiedArrayDeclaration::<S>::demand();
            d.copy_bytes = d
                .copy_bytes
                .checked_add(size_of::<Option<Self>>())
                .ok_or_else(invalid)?;
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < 3""",
     """            let (d, work, _) = Self::close_quote()?;
            if !retained_clone_grant_admits(effect.grant(), d) || effect.remaining_work_units()? < work"""),
])

p = base / "📋️packet/origin.rs"
edit(p, "origin.rs", [("type Coordinates =", """impl PacketOrigin<semio_framework_pack_json::ClipboardOctetReader> {
    /// 📏️ Quotes the selected column or row child before lending the original packet.
    pub fn numeric_close_quote(&self) -> Result<(RetirementDemand, u64, usize), ValueError> {
        let next = if self.column.is_empty() { &self.row } else { &self.column };
        if let Some(reader) = next.reader.as_ref() {
            let (demand, work) = reader.numeric_close_quote()?;
            return Ok((demand, work, 1));
        }
        let bytes = size_of::<Option<IssuedValueSpan<semio_framework_pack_json::ClipboardOctetReader>>>();
        Ok((RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, 1))
    }
}

type Coordinates =""")])

edit(base / "📋️native/🦀️.rs", "borrowed-packet.rs", [
    prepend("pub fn close_packet(", """/// 📏️ Quotes the same first retained child that packet retirement will visit.
pub(crate) fn close_quote(&self) -> Result<Option<(RetirementDemand, u64, usize)>, ValueError> {
    if !self.closing {
        return Ok(Some((RetirementDemand { copy_bytes: size_of::<bool>(), depth: 1, ..Default::default() }, 1, 1)));
    }
    if self.array.is_some() {
        let (demand, work, items) = AcceptedArray::<ClipboardOctetReader>::close_quote()?;
        return self.packet.as_ref().ok_or_else(fault)?.native_child_quote(demand, work, items).map(Some);
    }
    if self.coordinator.is_some() { return Ok(None); }
    if !self.origin.is_empty() {
        let (demand, work, items) = self.origin.numeric_close_quote()?;
        return self.packet.as_ref().ok_or_else(fault)?.native_child_quote(demand, work, items).map(Some);
    }
    let raw = self.packet.as_ref().ok_or_else(fault)?;
    raw.close_quote()
}
"""),
])

edit(base / "📋️native/action_packet.rs", "action-packet.rs", [
    prepend("    /// ♻️ Returns packet, projection and arguments", """    /// 📏️ Price of the next retained packet child, including the original argument return.
    pub fn close_quote(&self, body: usize) -> Result<Option<(RetirementDemand, u64, usize)>, ValueError> {
        let slot = |copy_bytes| (RetirementDemand { copy_bytes, depth: 1, ..Default::default() }, 1, 1);
        if self.terminal_is_empty() { return Ok(None); }
        if !self.closing { return Ok(Some(slot(size_of::<bool>()))); }
        if !self.packet.terminal_is_empty() { return self.packet.close_quote(); }
        if !self.retained_fragment.terminal_is_empty() {
            let (demand, work) = self.retained_fragment.close_quote()?;
            return Ok(Some((demand, work, 1)));
        }
        if self.fragment.is_some() { return Ok(Some(slot(size_of::<Option<FragmentProjection>>()))); }
        let arguments = self.arguments.as_ref().ok_or_else(invalid)?;
        if arguments.terminal_is_empty() { return Ok(Some(slot(size_of::<Option<OwnedArgumentSource>>()))); }
        let (demand, work) = arguments.close_quote(body)?;
        Ok(Some((demand, work, 1)))
    }

"""),
])
(stage / "packet-parents.json").write_text(json.dumps(entries, indent=2) + "\n")
print(entries)

from pathlib import Path

path = Path("🧰️framework/🔨️modules/🖱️ui/🧬️contract/📃️document/🎟️assembly/🦀️.rs")
raw = path.read_bytes()
eol = "\r\n" if b"\r\n" in raw else "\n"
original = raw.decode("utf-8").replace("\r\n", "\n")
updated = original.replace(
    "    Allocation,\n    MissingRoot,",
    "    Allocation,\n    ResidentQuote { items: usize, bytes: usize, minimum_items: usize, minimum_bytes: usize },\n    ResidentReprice { cause: UiResidentFault, items: usize, bytes: usize, minimum_items: usize, minimum_bytes: usize },\n    MissingRoot,",
)
old = """        if limits.bytes < minimum || limits.items < slot.nodes.len() {
            return Err(error(UiDocumentAssemblyErrorKind::Allocation));
        }
        let permit = slot.resident.as_mut().ok_or_else(|| error(UiDocumentAssemblyErrorKind::Stale))?;
        let progressed = permit.try_reprice(limits).map_err(resident_error)?;
"""
new = """        let minimum_items = slot.nodes.len();
        if limits.bytes < minimum || limits.items < minimum_items {
            return Err(error(UiDocumentAssemblyErrorKind::ResidentQuote { items: limits.items, bytes: limits.bytes, minimum_items, minimum_bytes: minimum }));
        }
        let permit = slot.resident.as_mut().ok_or_else(|| error(UiDocumentAssemblyErrorKind::Stale))?;
        let progressed = permit.try_reprice(limits).map_err(|cause| match cause {
            UiResidentFault::Capacity | UiResidentFault::InvalidLimits => error(UiDocumentAssemblyErrorKind::ResidentReprice { cause, items: limits.items, bytes: limits.bytes, minimum_items, minimum_bytes: minimum }),
            _ => resident_error(cause),
        })?;
"""
assert updated != original and updated.count(old) == 1
updated = updated.replace(old, new)
assert path.read_bytes() == raw
path.write_bytes((updated).replace("\n", eol).encode("utf-8"))
print(path)

from pathlib import Path

editor = Path("✏️s/🔌️plugins/📑️tender/🗿️artifacts/tendering/✏️editor")

def update(path, edits):
    old = path.read_text()
    new = old
    for before, after in edits:
        assert new.count(before) == 1, before
        new = new.replace(before, after)
    path.write_text(new)

update(editor / "📨️bids/🦀️.rs", [
    ('pub(super) const COPY: &str = "exportTenderCopy";', 'pub(super) const COPY: &str = "exportTenderCopy";\npub(super) const APPLY_LAYOUT: &str = "applyTenderLayout";'),
    ("const FILES: [FileActionSpec; 7]", "const FILES: [FileActionSpec; 8]"),
    ('maximum_bytes: MAX_DOCUMENT as u32 },\n];\n\nfn label', 'maximum_bytes: MAX_DOCUMENT as u32 },\n    FileActionSpec { action: APPLY_LAYOUT, accept: ".layout.json", media_type: "application/json", maximum_bytes: MAX_DOCUMENT as u32 },\n];\n\nfn label'),
    ('fn commands() -> [CommandDefinition; 16]', 'fn commands() -> [CommandDefinition; 17]'),
    ('''        } else {
            label(
                "Choose a matching bid''', '''        } else if spec.action == APPLY_LAYOUT {
            label(
                "Apply edits from a Layout copy of this revision as one undoable change.",
                "Änderungen aus einer Layout-Kopie dieser Revision in einem rückgängig machbaren Schritt übernehmen.",
            )
        } else {
            label(
                "Choose a matching bid'''),
    ('options.into()).required()]),\n    ]', 'options.into()).required()]),\n        pick(&FILES[7], label("Apply Tender Layout edits", "Änderungen aus LV-Layout übernehmen")),\n    ]'),
    ('    ApplySia,\n}', '    ApplySia,\n    ApplyLayout,\n}'),
    ('            SIA => Self::ApplySia,', '            SIA => Self::ApplySia,\n            APPLY_LAYOUT => Self::ApplyLayout,'),
    ('            Self::ApplySia => SIA,', '            Self::ApplySia => SIA,\n            Self::ApplyLayout => APPLY_LAYOUT,'),
    ('''    fn finish(&mut self) -> Result<Option<Vec<TenderMutation>>, MediaError> {
        let bytes = self.bytes.take().ok_or_else(|| refusal("Bid stream is closed"))?;
        let checked = match self.picker {''', '''    fn finish(&mut self) -> Result<Option<Vec<TenderMutation>>, MediaError> {
        let closed = if matches!(self.picker, Picker::ApplyLayout) { "Layout stream is closed" } else { "Bid stream is closed" };
        let bytes = self.bytes.take().ok_or_else(|| refusal(closed))?;
        let checked = match self.picker {
            Picker::ApplyLayout => {
                let error = |message| MediaError::Payload("tender.layout".into(), message);
                let source = semio_tendering::embedded_layout_tender(&bytes).map_err(error)?;
                if source != self.base {
                    return Err(error(match self.locale {
                        Locale::De => "Die Layout-Kopie stammt aus einem anderen LV oder einer anderen Revision.",
                        _ => "The Layout copy belongs to a different bill or revision.",
                    }.into()));
                }
                let checked = semio_tendering::read_layout_tender(&bytes).map_err(error)?;
                if checked == self.base {
                    return Ok(Some(Vec::new()));
                }
                let edit = encode_mutation(&self.document, checked).map_err(|e| error(e.message))?;
                return Ok(Some(vec![edit]));
            }'''),
    ('''        let bytes = self.bytes.as_mut().ok_or_else(|| refusal("Bid stream is closed"))?;
        if chunk.len() > MAX_DOCUMENT - bytes.len() {
            self.bytes = None;
            return Err(refusal("Bid exceeds 2 MiB"));
        }''', '''        let layout = matches!(self.picker, Picker::ApplyLayout);
        let tag = if layout { "tender.layout" } else { "tender.bid" };
        let error = |message: &str| MediaError::Payload(tag.into(), message.into());
        let bytes = self.bytes.as_mut().ok_or_else(|| error(if layout { "Layout stream is closed" } else { "Bid stream is closed" }))?;
        if chunk.len() > MAX_DOCUMENT - bytes.len() {
            self.bytes = None;
            return Err(error(if layout { "Layout exceeds 2 MiB" } else { "Bid exceeds 2 MiB" }));
        }'''),
])
update(editor / "🧵️retained/🦀️.rs", [
    ("const TOOLS: [&str; 23]", "const TOOLS: [&str; 24]"),
    ("bids::OFFER, bids::COPY];", "bids::OFFER, bids::COPY, bids::APPLY_LAYOUT];"),
    ("{ tool_id: bids::COPY, lanes: &[ArtifactToolPublicationLane::HostOnly] },", "{ tool_id: bids::COPY, lanes: &[ArtifactToolPublicationLane::HostOnly] },\n        ArtifactToolPublicationContract { tool_id: bids::APPLY_LAYOUT, lanes: &[ArtifactToolPublicationLane::HostOnly] },"),
])

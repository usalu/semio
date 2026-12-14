import {createHash} from "node:crypto";
import {existsSync, readFileSync, lstatSync, mkdtempSync, mkdirSync, renameSync, writeFileSync} from "node:fs";
import {join, dirname} from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const source = join(generated, "zej-house-bcf-and-material-inventory");
const target = join(generated, "house-bcf-mounted-retirement");
const hash = (value: string | Buffer) => createHash("sha256").update(value).digest("hex");
function verified(path: string, digest: string) {
    if (!lstatSync(path).isFile()) throw Error("Non-regular source " + path);
    const value = readFileSync(path);
    if (hash(value) !== digest) throw Error("Changed source " + path);
    return value.toString();
}
function replace(source: string, oldValue: string, newValue: string) {
    if (source.split(oldValue).length !== 2) throw Error("Non-unique anchor " + oldValue);
    return source.replace(oldValue, () => newValue);
}
function closeQuote(source: string, owner: string, quote: string) {
    const start = source.indexOf("impl " + owner + " {");
    const at = source.indexOf("    pub fn close_slot(", start);
    if (start < 0 || at < 0 || source.slice(start + 1, at).includes("\nimpl ")) throw Error("Missing close for " + owner);
    return source.slice(0, at) + quote + "\n" + source.slice(at);
}

function quoteIfc(source: string) {
    const simple: [string, string[]][] = [
        ["Version", []], ["TextField", []], ["Header", []], ["CommentSeed", []],
        ["TopicPrefix", ["header", "title"]], ["PrioritySuffix", ["priority", "prefix"]],
        ...["Labels", "CreationDate", "TopicTail", "TopicClose", "FirstComment", "CommentDate", "CommentText", "CommentClose", "ViewpointReference", "MarkupClose", "ViewpointOpening", "ProductLookup", "Camera", "Clipping"].map(name => [name, ["previous"]] as [string, string[]]),
        ["Selection", ["lookup", "previous"]],
    ];
    for (const [name, fields] of simple) {
        const owner = "OriginalBcf" + name;
        const visibility = name === "Version" || name === "ViewpointOpening" ? "pub " : "";
        const branches = fields.map(field => "        if let Some(owner) = self." + field + ".as_ref() { return owner.close_copy_bytes(); }");
        source = closeQuote(source, owner, [
            ...(visibility ? ["    /// 🧾 Quotes the stored frame for the next exact BCF cursor retirement."] : []),
            "    " + visibility + "fn close_copy_bytes(&self) -> usize {",
            ...branches,
            "        size_of::<Option<Self>>()",
            "    }",
        ].join("\n"));
    }
    source = closeQuote(source, "OriginalBcfVisibility", [
        "    fn close_copy_bytes(&self) -> usize {",
        "        if let Some(lookup) = self.lookup.as_ref() { return lookup.close_copy_bytes(); }",
        "        match self.previous.as_ref() {",
        "            Some(BcfVisibilityPrevious::Opening(Some(owner))) => owner.close_copy_bytes(),",
        "            Some(BcfVisibilityPrevious::Selection(Some(owner))) => owner.close_copy_bytes(),",
        "            Some(_) => size_of::<Option<BcfVisibilityPrevious>>(),",
        "            None => size_of::<Option<Self>>(),",
        "        }",
        "    }",
    ].join("\n"));
    source = replace(source,
        "            let closed = match previous { BcfVisibilityPrevious::Opening(slot) => OriginalBcfViewpointOpening::close_slot(slot, graph, read, cx)?, BcfVisibilityPrevious::Selection(slot) => OriginalBcfSelection::close_slot(slot, graph, read, cx)? };\n            if closed { owner.previous = None; } return Ok(false);",
        [
            "            match previous {",
            "                BcfVisibilityPrevious::Opening(slot) if slot.is_some() => { OriginalBcfViewpointOpening::close_slot(slot, graph, read, cx)?; },",
            "                BcfVisibilityPrevious::Selection(slot) if slot.is_some() => { OriginalBcfSelection::close_slot(slot, graph, read, cx)?; },",
            "                _ => {",
            "                    if !cx.charge_retirement_retained_item(size_of::<Option<BcfVisibilityPrevious>>(), 0, 0)? { return Ok(false); }",
            "                    owner.previous = None;",
            "                },",
            "            }",
            "            return Ok(false);",
        ].join("\n"));
    for (const phase of ["Markup", "Viewpoint"]) {
        const owner = "OriginalBcf" + phase;
        const start = source.indexOf("    pub fn close_slot(", source.indexOf("impl " + owner + " {"));
        const close = source.slice(start, source.indexOf("\n    }\n}", start));
        const branches = Array.from(close.matchAll(/^\s+(Bcf\w+Phase::.+?) if (\w+)\.is_some\(\) => \{\n\s+OriginalBcf\w+::close_slot\(\2, graph, read, cx\)\?;/gm));
        if (branches.length !== (phase === "Markup" ? 16 : 5)) throw Error("Changed close phases " + owner + " " + branches.length);
        source = closeQuote(source, owner, [
            "    /// 🧹 Quotes the active cursor frame before retiring the XML owner.",
            "    pub fn close_copy_bytes(&self) -> usize {",
            "        match &self.phase {",
            ...branches.map(([, pattern, binding]) => "            " + pattern.replace(new RegExp("\\b" + binding + "\\b"), binding + ": Some(owner)").replace("(" + binding + ": Some(owner))", "(Some(owner))") + " => owner.close_copy_bytes(),"),
            "            _ => size_of::<Option<Self>>(),",
            "        }",
            "    }",
        ].join("\n"));
    }
    source = replace(source,
        "type BcfMemberBytes = semio_framework_value::PagedList<u8, { usize::MAX }>;",
        [
            "type BcfMemberBytes = semio_framework_value::PagedList<u8, { usize::MAX }>;",
            "",
            "fn bcf_retained_frame(copy_bytes: usize) -> semio_framework_value::RetirementDemand {",
            "    semio_framework_value::RetirementDemand { copy_bytes, depth: 1, ..Default::default() }",
            "}",
        ].join("\n"));
    for (const phase of ["Version", "Markup", "Viewpoint"]) {
        source = closeQuote(source, "OriginalBcfPaged" + phase, [
            "    /// 📏 Quotes the next XML body retirement effect or cursor-frame transfer.",
            "    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {",
            "        use semio_framework_value::retirement::controlled::ControlledRetirement;",
            "        let frame = size_of::<Option<ControlledRetirement<BcfMemberBytes>>>();",
            "        if let Some(retirement) = self.retirement.as_ref() {",
            "            return if retirement.terminal_is_empty() { Ok(bcf_retained_frame(frame)) } else { retirement.selected_demand(bytes) };",
            "        }",
            "        if self.body.is_some() { return Ok(bcf_retained_frame(frame)); }",
            "        Ok(bcf_retained_frame(self." + phase.toLowerCase() + ".as_ref().map_or(size_of::<Option<Self>>(), OriginalBcf" + phase + "::close_copy_bytes)))",
            "    }",
        ].join("\n"));
    }
    source = closeQuote(source, "OriginalBcfZipName", [
        "    /// 🏷️ Quotes the funded name allocation or owned text retirement action.",
        "    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {",
        "        use semio_framework_value::retirement::{allocation_return::uninitialized_arc_release_demand, controlled::ControlledRetirement};",
        "        if self.backing.is_some() { return Ok(uninitialized_arc_release_demand(&self.backing)); }",
        "        let frame = size_of::<Option<ControlledRetirement<String>>>();",
        "        if let Some(retirement) = self.retirement.as_ref() {",
        "            return if retirement.terminal_is_empty() { Ok(bcf_retained_frame(frame)) } else { retirement.selected_demand(bytes) };",
        "        }",
        "        Ok(bcf_retained_frame(if self.text.is_some() { frame } else { size_of::<Option<Self>>() }))",
        "    }",
    ].join("\n"));
    source = replace(source, "impl BcfZipSource {\n", [
        "impl BcfZipSource {",
        "    fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {",
        "        match self {",
        "            Self::Version(Some(owner)) => owner.close_demand(bytes),",
        "            Self::Markup(Some(owner)) => owner.close_demand(bytes),",
        "            Self::Viewpoint(Some(owner)) => owner.close_demand(bytes),",
        "            _ => Ok(Default::default()),",
        "        }",
        "    }",
        "",
        "    fn needs_body_return(&self) -> Result<bool, semio_framework_value::ValueError> {",
        "        match self {",
        "            Self::Version(Some(owner)) => Ok(owner.body.is_none()),",
        "            Self::Markup(Some(owner)) => Ok(owner.body.is_none()),",
        "            Self::Viewpoint(Some(owner)) => Ok(owner.body.is_none()),",
        "            _ => Err(semio_framework_value::ValueError::invariant(\"BCF ZIP body owner missing\")),",
        "        }",
        "    }",
        "",
    ].join("\n"));
    source = replace(source, "owner.source.body_slot().ok_or_else(|| ValueError::invariant(\"BCF ZIP body owner missing\"))?.is_none()", "owner.source.needs_body_return()?");
    source = closeQuote(source, "OriginalBcfZipEntry", [
        "    /// 🗜️ Quotes the next compressor, source body, or member-name close action.",
        "    pub fn close_demand(&self, bytes: usize) -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {",
        "        if !self.closing { return Ok(bcf_retained_frame(size_of::<bool>() + size_of::<Option<u8>>())); }",
        "        if let Some(entry) = self.entry.as_ref() {",
        "            if !entry.encoder_is_closed() { return entry.retirement_demands(); }",
        "            if self.source.needs_body_return()? { return Ok(bcf_retained_frame(size_of::<Option<BcfMemberBytes>>())); }",
        "            if !entry.terminal_is_empty() { return Ok(bcf_retained_frame(size_of::<Option<std::sync::Arc<String>>>())); }",
        "            return Ok(bcf_retained_frame(size_of::<Option<semio_framework_deflate::zip_archive::IssuedDeflatedEntry<BcfMemberBytes>>>()));",
        "        }",
        "        if self.source.authority().is_some() { return self.source.close_demand(bytes); }",
        "        Ok(bcf_retained_frame(size_of::<Option<Self>>()))",
        "    }",
    ].join("\n"));
    return source;
}

function quotePages(source: string) {
    source = replace(source, 'const IFC_MIME: &str = "application/x-step";',
        'const IFC_MIME: &str = "application/x-step";\nconst BCF_SUFFIX: &str = ".bcfzip";\nconst BCF_MIME: &str = "application/zip";');
    source = replace(source,
        "    graph_identity: Option<usize>,\n    directory: Option<BcfDirectory<N>>,",
        "    graph_identity: Option<usize>,\n    directory: Option<BcfDirectory<N>>,\n    filename: SegmentedFilename,\n    named: bool,");
    source = replace(source,
        "Self { source, graph_identity: None, directory: None, entry: None,",
        "Self { source, graph_identity: None, directory: None, filename: Default::default(), named: false, entry: None,");
    source = replace(source, "type BcfCentral = semio_framework_deflate::zip_archive::IssuedDeflatedCentral;", [
        "type BcfCentral = semio_framework_deflate::zip_archive::IssuedDeflatedCentral;",
        "",
        "fn bcf_frame(copy_bytes: usize) -> RetirementDemand {",
        "    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }",
        "}",
    ].join("\n"));
    const archive = [
        "    fn take_download(&mut self, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {",
        "        self.check(read, cx)?;",
        "        if self.closing || !self.sealed { return Ok(None); }",
        "        if cx.is_cancelled() { return Err(ValueError::literal(ValueRefusalKind::Canceled, \"BCF download cancelled\").into()); }",
        "        let output = self.output.original_mut().ok_or_else(|| ValueError::invariant(\"BCF archive output retiring\"))?;",
        "        let Some(chunks) = output.chunks.as_ref() else { return Ok(None); };",
        "        if !chunks.is_sealed() { return Err(ValueError::invariant(\"BCF download queue is not sealed\").into()); }",
        "        if !self.named {",
        "            let model = read.try_get().ok_or_else(|| ValueError::invariant(\"BCF download source absent\"))?;",
        "            self.named = self.filename.advance(&model.project.name, BCF_SUFFIX.len() + BCF_MIME.len(), cx)?;",
        "            return Ok(None);",
        "        }",
        "        if !output.metadata.ready() {",
        "            output.metadata.retain(self.filename.stem(), BCF_SUFFIX, BCF_MIME, cx)?;",
        "            return Ok(None);",
        "        }",
        "        if !cx.charge_retained_item(size_of::<Option<ArtifactOutputChunks>>() + size_of::<Option<ArtifactDownloadOutput>>(), 0, 0)? { return Ok(None); }",
        "        let chunks = output.chunks.take().expect(\"sealed BCF download queue\");",
        "        Ok(Some(output.metadata.download(chunks)?))",
        "    }",
        "",
        "    fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {",
        "        if !self.closing { return Ok(bcf_frame(size_of::<bool>())); }",
        "        if let Some(entry) = self.entry.as_ref() { return entry.close_demand(bytes); }",
        "        if self.central.is_some() { return Ok(bcf_frame(2 * size_of::<Option<BcfCentral>>())); }",
        "        if let Some(directory) = self.directory.as_ref() {",
        "            if !self.directory_closing { return Ok(bcf_frame(size_of::<bool>())); }",
        "            if !directory.terminal_is_empty() { return directory.close_demand(); }",
        "            return Ok(bcf_frame(size_of::<Option<BcfDirectory<N>>>()));",
        "        }",
        "        if self.backing.is_reserved() { return Ok(self.backing.release_demand()); }",
        "        if self.boxed_page.is_some() { return Ok(OriginalIfcPages::page_transfer_demand()); }",
        "        if !self.output.terminal_is_empty() { return self.output.selected_demand(bytes); }",
        "        Ok(bcf_frame(size_of::<Option<Self>>()))",
        "    }",
    ].join("\n");
    source = replace(source, "    pub fn close_slot(slot: &mut Option<Self>, record: &mut Option<BcfCentral>", archive + "\n\n    pub fn close_slot(slot: &mut Option<Self>, record: &mut Option<BcfCentral>");
    return closeQuote(source, "OriginalBcfDocumentArchive", [
        "    /// 📦 Publishes the sealed archive as the original host download.",
        "    pub fn take_download(&mut self, read: &SnapshotRead<ModelSnapshot>, cx: &mut StepContext<'_>) -> Result<Option<ArtifactDownloadOutput>, OriginalTurnFailure> {",
        "        self.check(read, cx)?;",
        "        if !self.sealed || self.closing { return Ok(None); }",
        "        self.archive.as_mut().ok_or_else(|| ValueError::invariant(\"BCF document archive missing\"))?.take_download(read, cx)",
        "    }",
        "",
        "    /// 📐 Quotes the original archive's next exact cancellation or retirement action.",
        "    pub fn close_demand(&self, bytes: usize) -> Result<RetirementDemand, ValueError> {",
        "        if !self.closing { return Ok(bcf_frame(size_of::<bool>())); }",
        "        if let Some(owner) = self.retire_name.as_ref() {",
        "            return if owner.terminal_is_empty() { Ok(bcf_frame(size_of::<Option<ControlledRetirement<SharedUtf8>>>())) } else { owner.selected_demand(bytes) };",
        "        }",
        "        if self.name.is_some() { return Ok(bcf_frame(size_of::<Option<std::sync::Arc<String>>>() + size_of::<Option<ControlledRetirement<SharedUtf8>>>())); }",
        "        if self.record.is_some() { return Ok(bcf_frame(size_of::<Option<BcfCentral>>() + size_of::<Option<std::sync::Arc<String>>>())); }",
        "        if let Some(entry) = self.entry.as_ref() { return entry.close_demand(bytes); }",
        "        if let Some(archive) = self.archive.as_ref() { return archive.close_demand(bytes); }",
        "        if let Some(name) = self.naming.as_ref() { return name.close_demand(bytes); }",
        "        if let Some(opening) = self.opening.as_ref() { return Ok(bcf_frame(opening.close_copy_bytes())); }",
        "        match &self.phase {",
        "            BcfDocumentPhase::Version(_, Some(owner)) => owner.close_demand(bytes),",
        "            BcfDocumentPhase::Version(Some(owner), _) => Ok(bcf_frame(owner.close_copy_bytes())),",
        "            BcfDocumentPhase::Markup(_, Some(owner)) => owner.close_demand(bytes),",
        "            BcfDocumentPhase::Markup(Some(owner), _) => Ok(bcf_frame(owner.close_copy_bytes())),",
        "            BcfDocumentPhase::Viewpoint(_, _, Some(owner)) => owner.close_demand(bytes),",
        "            BcfDocumentPhase::Viewpoint(_, Some(owner), _) => Ok(bcf_frame(owner.close_copy_bytes())),",
        "            BcfDocumentPhase::Viewpoint(Some(owner), _, _) => Ok(bcf_frame(owner.close_copy_bytes())),",
        "            _ => Ok(bcf_frame(size_of::<Option<Self>>())),",
        "        }",
        "    }",
    ].join("\n"));
}

const inventory: [string, string | null, string, string][] = JSON.parse(verified(join(source, "inventory.json"), "0573ef1855c84bb3012a148877f14806a0be5e68f33861660df5be79cbca8955"));
if (existsSync(target)) throw Error("Stage already exists");
const descriptions = [
    ["/🚪️io/📤️export/🏗️ifc/🦀️.rs", quoteIfc],
    ["/📤️export-model/🏗️ifc-pages/🦀️.rs", quotePages],
] as const;
const changes = descriptions.map(([ends, patch]) => {
    const row = inventory.find(([path]) => path.includes("/🏙️bim/") && path.endsWith(ends));
    if (!row) throw Error("Missing " + ends);
    const [path, live, preimage] = row;
    if (live === null) {
        if (existsSync(path)) throw Error("Upstream created staged path " + path);
    } else verified(path, live);
    const body = patch(verified(join(source, "tree", path), preimage));
    return {path, live, preimage, body, postimage: hash(body)};
});
const pending = mkdtempSync(target + "-");
for (const {path, body} of changes) {
    const out = join(pending, "tree", path);
    mkdirSync(dirname(out), {recursive: true});
    writeFileSync(out, body);
}
const manifest = JSON.stringify(changes.map(({path, live, preimage, postimage}) => [path, live, preimage, postimage])) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest), paths: changes.length}));

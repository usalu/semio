import sys
def sub(path, old, new, count=1):
    s=open(path,encoding="utf-8").read()
    n=s.count(old)
    if n!=count: sys.exit(f"{path}: expected {count} of {old[:80]!r}, found {n}")
    open(path,"w",encoding="utf-8").write(s.replace(old,new))
R="🧰️framework/🔨️modules/📡️replication"
ST="🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store"
M=R+"/🎮️mutation"
sub(M+"/🦀️.rs",'#[path="❄️reference/🦀️.rs"]\n','#[path = "🔗️stored-link/🦀️.rs"]\nmod stored_link;\npub use stored_link::StoredLink;\n\n#[path="❄️reference/🦀️.rs"]\n')
sub(M+"/📦️packages/🦀️rust/Cargo.toml",'semio-framework-hash = { path = "../../../../🔏️hash/📦️packages/🦀️rust" }\nserde =','semio-framework-hash = { path = "../../../../🔏️hash/📦️packages/🦀️rust" }\nsemio-framework-pixels-tiles = { path = "../../../../🔲️pixels/🧱️tiles/📦️packages/🦀️rust" }\nserde =')
sub(R+"/📦️packages/🦀️rust/🦀️.rs","ByteTreeWriter, StoredReference,","ByteTreeWriter, StoredLink, StoredReference,",2)
sub("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs","ImageReference, StoredReference, ENVELOPE","ImageReference, StoredLink, StoredReference, ENVELOPE")
p=R+"/🔗️causal/🦀️.rs"
s=open(p,encoding="utf-8").read()
a=s.index("    /// 🖼️ The stored images among [`Self::stored_references`].")
b=s.index("\n}\n",a)
s=s[:a].rstrip(" \n")+"""

    /// 🌲️ The roots of the trees behind [`Self::stored_references`]; `None` when the line is not canonical.
    pub fn stored_links(&self) -> Option<Vec<semio_framework_replication_mutation::StoredLink>> {
        self.stored_references()?.iter().map(semio_framework_replication_mutation::StoredLink::root).collect()
    }"""+s[b:]
open(p,"w",encoding="utf-8").write(s)

p=ST+"/🔄️sync/🫧️blob-transfer/🦀️.rs"
sub(p,"//! 🫧️ The blob side of one hub document socket, without IO: what to ask and send so that the hub holds every image an\n//! edit names, and what to ask so that this device holds every image another replica's edit names. Both walk the tile\n//! trees,","//! 🫧️ The blob side of one hub document socket, without IO: what to ask and send so that the hub holds every image and\n//! byte file an edit names, and what to ask so that this device holds what another replica's edit names. Both walk the\n//! trees,")
sub(p,"use semio_framework_pixels_tiles::{blob_links, image_link, unwrap_blob, wrap_blob, TileBlobKind, TileEncoding, TileLink, TiledImageRef};","use semio_framework_pixels_tiles::{blob_links, image_link, unwrap_blob, wrap_blob, TileEncoding, TiledImageRef};")
sub(p,"ImageReference, MutationEnvelope, StoredReference,","ImageReference, MutationEnvelope, StoredLink, StoredReference,")
s=open(p,encoding="utf-8").read()
a=s.index("/// 👁️ The images every line names, byte files left out")
b=s.index("/// 🌲️ The link a blob nobody described")
s=s[:a]+"""/// 👁️ The roots every canonical line names; one line that is not canonical refuses them all.
pub fn reference_line_links(lines: &[String]) -> Result<Vec<StoredLink>, BlobTransferFault> {
    StoredLink::roots(lines.iter().map(String::as_str)).ok_or(BlobTransferFault::Unreadable)
}

/// 🔗️ The roots of everything `envelopes` name; a line that cannot be read refuses them all.
pub fn envelope_stored_links<'a>(envelopes: impl IntoIterator<Item = &'a MutationEnvelope>) -> Result<Vec<StoredLink>, BlobTransferFault> {
    envelopes.into_iter().try_fold(Vec::new(), |mut links, envelope| {
        links.extend(envelope.stored_links().ok_or(BlobTransferFault::Unreadable)?);
        Ok(links)
    })
}

"""+s[b:]
s=s.replace("/// 🔤️ A line of image references that cannot be read; it is never read as naming no images.","/// 🔤️ A line of references that cannot be read; it is never read as naming nothing.")
s=s.replace("fn root_link(hash: BlobAddress, bytes: &[u8]) -> Option<TileLink> {","fn root_link(hash: BlobAddress, bytes: &[u8]) -> Option<StoredLink> {")
s=s.replace("blob_links(&link, bytes).is_ok().then_some(link)","blob_links(&link, bytes).is_ok().then(|| link.into())")
s=s.replace("walk: Vec<TileLink>,","walk: Vec<StoredLink>,").replace("seen: HashSet<TileLink>,","seen: HashSet<StoredLink>,")
s=s.replace("/// ➕️ Names images. A finished","/// ➕️ Names trees. A finished")
s=s.replace("pub fn add(&mut self, links: impl IntoIterator<Item = TileLink>) {\n        let links: Vec<TileLink>","pub fn add(&mut self, links: impl IntoIterator<Item = StoredLink>) {\n        let links: Vec<StoredLink>")
s=s.replace("""            let children = match link.kind {
                TileBlobKind::Tile { .. } => Vec::new(),
                _ => {
                    let bytes = load(&link.hash).ok_or(BlobTransferFault::Missing(link.hash))?;
                    blob_links(&link, &bytes).map_err(|_| BlobTransferFault::Malformed(link.hash))?
                }
            };
            self.walk.pop();
            if self.named.insert(link.hash) {
                self.unasked.push_back(link.hash);
            }""","""            let hash = link.hash();
            let children = if link.is_leaf() {
                Vec::new()
            } else {
                let bytes = load(&hash).ok_or(BlobTransferFault::Missing(hash))?;
                link.children(&bytes).ok_or(BlobTransferFault::Malformed(hash))?
            };
            self.walk.pop();
            if self.named.insert(hash) {
                self.unasked.push_back(hash);
            }""")
s=s.replace("Option<TileLink>","Option<StoredLink>")
s=s.replace("""    /// ➕️ Names images to hold.
    pub fn add(&mut self, links: impl IntoIterator<Item = TileLink>) {
        for link in links {
            self.push(link.hash, Some(link));""","""    /// ➕️ Names trees to hold.
    pub fn add(&mut self, links: impl IntoIterator<Item = StoredLink>) {
        for link in links {
            self.push(link.hash(), Some(link));""")
s=s.replace("""            for child in blob_links(&link, bytes).map_err(|_| BlobTransferFault::Malformed(hash))? {
                self.push(child.hash, Some(child));""","""            for child in link.children(bytes).ok_or(BlobTransferFault::Malformed(hash))? {
                self.push(child.hash(), Some(child));""")
open(p,"w",encoding="utf-8").write(s)

sub(ST+"/🔄️sync/🦀️.rs","envelope_image_links, image_reference_lines, parse_image_reference_lines,","envelope_stored_links, image_reference_lines, reference_line_links,")
sub(ST+"/🔄️sync/🖥️native/🎭️actor/🦀️.rs","envelope_image_links, parse_image_reference_lines,","envelope_stored_links, reference_line_links,")

A=ST+"/🔄️sync/🖥️native/🎭️actor"
p=A+"/🫧️actor-blobs/🦀️.rs"
sub(p,"envelope_image_links(envelopes).map_or(true, |links| links.iter().any(|link| !self.held_roots.contains(&link.hash)))","envelope_stored_links(envelopes).map_or(true, |links| links.iter().any(|link| !self.held_roots.contains(&link.hash())))")
sub(p,"match envelope_image_links(&self.outbox) {\n            Ok(links) => links.into_iter().filter(|link| !self.held_roots.contains(&link.hash)).collect(),","match envelope_stored_links(&self.outbox) {\n            Ok(links) => links.into_iter().filter(|link| !self.held_roots.contains(&link.hash())).collect(),")
sub(p,"self.held_roots.extend(waiting.iter().map(|link| link.hash));","self.held_roots.extend(waiting.iter().map(|link| link.hash()));")
sub(p,"match envelope_image_links(envelopes) {","match envelope_stored_links(envelopes) {")
sub(p,"for link in envelope_image_links(&sent).unwrap_or_default() {\n            self.held_roots.remove(&link.hash);","for link in envelope_stored_links(&sent).unwrap_or_default() {\n            self.held_roots.remove(&link.hash());")
p=A+"/📁️actor-folder-persistence-and-watcher/🦀️.rs"
sub(p,"envelopes.iter().map(MutationEnvelope::image_references).collect","envelopes.iter().map(MutationEnvelope::stored_links).collect")
sub(p,"match parse_image_reference_lines(lines) {","match reference_line_links(lines) {")
sub(p,"let roots: Vec<_> = self.unsecured_images.iter().map(|image| image_link(&TiledImageRef { width: image.width, height: image.height, root: image.root })).map(|link| (link.hash, link.kind)).collect();","let roots: Vec<_> = self.unsecured_images.iter().map(|link| (link.hash(), *link)).collect();")
sub(p,"let children = |hash, kind, bytes: &[u8]| blob_links(&TileLink { hash, kind }, bytes).ok().map(|links| links.into_iter().map(|link| (link.hash, link.kind)).collect());","let children = |_, link: StoredLink, bytes: &[u8]| link.children(bytes).map(|links| links.into_iter().map(|link| (link.hash(), link)).collect());")
sub(A+"/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs","unsecured_images: Vec<semio_framework_replication_mutation::ImageReference>,","unsecured_images: Vec<semio_framework_replication_mutation::StoredLink>,")

p="🌎️hub/🏗️bootstrap/🔌️document-socket/🫧️blob/🦀️.rs"
sub(p,"use protocol::{BlobAddress, BlobEncoding, BlobReply, BlobRequest, MutationEnvelope, BLOB_GET_MAXIMUM};\nuse semio_framework_pixels_tiles::{blob_links, image_link, unwrap_blob, wrap_blob, TileBlobKind, TileEncoding, TileLink, TiledImageRef};","use protocol::{BlobAddress, BlobEncoding, BlobReply, BlobRequest, MutationEnvelope, StoredLink, BLOB_GET_MAXIMUM};\nuse semio_framework_pixels_tiles::{unwrap_blob, wrap_blob, TileEncoding};")
sub(p,"validated: Mutex<HashSet<(BlobAddress, u64)>>,","validated: Mutex<HashSet<StoredLink>>,")
s=open(p,encoding="utf-8").read()
a=s.index("fn kind_key(kind: TileBlobKind)")
b=s.index("impl SocketBlobs {")
s=s[:a]+s[b:]
a=s.index("    /// 🔎️ Whether the space holds every image `envelopes` name")
s=s[:a]+"""    /// 🔎️ Whether the space holds everything `envelopes` name: each root and node is read and checked, each leaf is
    /// present. A batch that names none reads nothing.
    pub(crate) async fn admit_references(&self, state: &HubState, envelopes: &[MutationEnvelope]) -> Result<(), ReferenceRefusal> {
        let mut pending = Vec::new();
        for envelope in envelopes {
            pending.extend(envelope.stored_links().ok_or_else(|| ReferenceRefusal::Invalid("references are not canonical".into()))?);
        }
        if pending.is_empty() {
            return Ok(());
        }
        let control = SocketControl;
        let context = OperationContext::stall_bounded(BLOB_STALL_BOUND_MS, AuthorityLimits::maximum(), &control).map_err(|error| ReferenceRefusal::Store(error.to_string()))?;
        let service = Self::service(state);
        let reader = ArtifactBlobGrant { space_id: &self.space_id, may_read: true, may_write: false };
        let mut seen = self.validated.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let mut walked: Vec<StoredLink> = Vec::new();
        let mut leaves = Vec::new();
        while let Some(link) = pending.pop() {
            if !seen.insert(link) {
                continue;
            }
            if link.is_leaf() {
                leaves.push(ArtifactHash(link.hash()));
                continue;
            }
            let bytes = service.get(reader, ArtifactHash(link.hash()), &context).await.map_err(|fault| ReferenceRefusal::Store(fault.code().into()))?;
            let bytes = bytes.ok_or_else(|| ReferenceRefusal::Missing("a node of a referenced tree is not uploaded".into()))?;
            pending.extend(link.children(&bytes).ok_or_else(|| ReferenceRefusal::Invalid("a referenced tree is malformed".into()))?);
            walked.push(link);
        }
        for chunk in leaves.chunks(ARTIFACT_CAS_BLOB_QUERY_MAX) {
            if !service.missing(reader, chunk, &context).await.map_err(|fault| ReferenceRefusal::Store(fault.code().into()))?.is_empty() {
                return Err(ReferenceRefusal::Missing("blobs of a referenced tree are not uploaded".into()));
            }
        }
        let mut validated = self.validated.lock().unwrap_or_else(PoisonError::into_inner);
        if validated.len() + walked.len() > VALIDATED_LINKS_MAXIMUM {
            validated.clear();
        }
        validated.extend(walked.into_iter().take(VALIDATED_LINKS_MAXIMUM));
        Ok(())
    }
}
"""
s=s.replace("admission of envelopes that name images","admission of envelopes that name stored trees").replace("a batch that names an image the space does not hold whole","a batch that names a tree the space does not hold whole").replace("/// 🚫️ Why a batch that names images is not admitted.","/// 🚫️ Why a batch that names stored trees is not admitted.").replace("/// 🧨️ A named blob is not what an image tree holds there","/// 🧨️ A named blob is not what its tree holds there")
s=s.replace("use directory::os_directory::{ArtifactHash, DocumentScope};","use directory::os_directory::{ArtifactHash, DocumentScope};")
if "BlobAddress" not in s.split("use std::")[1]:
    s=s.replace("use protocol::{BlobAddress, ","use protocol::{")
open(p,"w",encoding="utf-8").write(s)
sub(A+"/🔌️actor-socket-types-bootstrap-control-and-folder-endpoint/🦀️.rs","HashSet<(semio_framework_blob_folder::BlobAddress, semio_framework_pixels_tiles::TileBlobKind)>,","HashSet<(semio_framework_blob_folder::BlobAddress, semio_framework_replication_mutation::StoredLink)>,")
sub(A+"/📁️actor-folder-persistence-and-watcher/🦀️.rs","use semio_framework_pixels_tiles::{blob_links, image_link, TileLink, TiledImageRef};","use semio_framework_replication_mutation::StoredLink;")
sub(A+"/🔗️actor-hub-link-and-bootstrap/🦀️.rs",'history_events_in_turn(&log, &self.document_id, &self.schema, self.actor_identity_grant).map_err(|error| format!("artifact bootstrap SPR failed: {error}"))?;\n','history_events_in_turn(&log, &self.document_id, &self.schema, self.actor_identity_grant).map_err(|error| format!("artifact bootstrap SPR failed: {error}"))?;\n        self.fetch_images(&events);\n')
T=ST+"/🔄️sync/🫧️blob-transfer/🧪️tests/🦀️.rs"
sub(T,"assert_eq!(parse_image_reference_lines(&lines), Ok(references));\n    let named = parse_image_reference_lines(&[fixture[\"mixed\"][\"line\"].as_str().unwrap().to_string()]).unwrap();","assert_eq!(reference_line_links(&lines), Ok(references.iter().map(|image| StoredLink::root(&StoredReference::Image(*image)).unwrap()).collect()));\n    let mixed = fixture[\"mixed\"][\"line\"].as_str().unwrap().to_string();\n    let named: Vec<ImageReference> = StoredReference::parse(&mixed).unwrap().into_iter().filter_map(|reference| match reference {\n        StoredReference::Image(image) => Some(image),\n        StoredReference::Bytes(_) => None,\n    }).collect();\n    assert_eq!(reference_line_links(std::slice::from_ref(&mixed)).unwrap().len(), mixed.split(',').count());")
sub(T,"assert_eq!(parse_image_reference_lines(&broken).unwrap_err()","assert_eq!(reference_line_links(&broken).unwrap_err()")
sub(T,"transfer.add([root]);\n        upload(&mut transfer, &mut hub, &local, lose_after","transfer.add([root.into()]);\n        upload(&mut transfer, &mut hub, &local, lose_after")
s=open(T,encoding="utf-8").read()
s=s.replace("add([root]);","add([root.into()]);").replace("local.remove(&root.hash);","local.remove(&root.hash);")
s+='''
/// 🧱️ One fixture file written by the repo's own tree writer; its root must be the one `@noble/hashes` computed.
fn byte_file(row: &Value) -> (Vec<u8>, Blobs) {
    let seed = row["seed"].as_u64().unwrap();
    let bytes: Vec<u8> = (0..row["byteSize"].as_u64().unwrap()).map(|at| (((at + seed + at / 65_536 * 7) % 251) ^ if at % 65_536 == 0 { at / 65_536 / 251 } else { 0 }) as u8).collect();
    let (mut blobs, mut writer) = (Blobs::new(), semio_os_spr::ByteTreeWriter::default());
    let mut sink = |hash, blob| {
        blobs.insert(hash, blob);
    };
    writer.push(&bytes, &mut sink).unwrap();
    let file = writer.finish(&mut sink).unwrap();
    assert_eq!(Some(StoredReference::Bytes(file)), StoredReference::parse(row["line"].as_str().unwrap()).map(|references| references[0]), "{}", row["name"]);
    (bytes, blobs)
}

#[test]
fn a_byte_file_an_edit_names_reaches_the_hub_and_a_second_device_whole_over_a_lost_socket() {
    let fixture: Value = serde_json::from_str(include_str!("🧫️fixtures/🧱️byte-files/🔣️.json")).expect("fixture");
    for row in fixture["files"].as_array().unwrap() {
        let (bytes, local) = byte_file(row);
        let count = row["blobs"].as_u64().unwrap() as usize;
        assert_eq!(local.len(), count, "{}", row["name"]);
        let links = reference_line_links(&[row["line"].as_str().unwrap().to_string()]).unwrap();
        let (mut author, mut hub) = (BlobUpload::default(), Hub::default());
        author.add(links.iter().copied());
        upload(&mut author, &mut hub, &local, Some(count.min(3)), None).unwrap();
        assert_eq!(hub.held, local);
        assert_eq!((author.status(false).completed, author.status(false).total), (count, count));
        let (mut reader, mut received) = (BlobFetch::default(), Blobs::new());
        reader.add(links);
        download(&mut reader, &mut hub, &mut received, Some(count.min(2)), None).unwrap();
        assert_eq!(received, local);
        let file = semio_os_spr::ByteReference { root: semio_os_spr::parse_address_text(row["root"].as_str().unwrap()).unwrap(), byte_size: bytes.len() as u64 };
        let mut tree = semio_os_spr::ByteTreeReader::new(&file).unwrap();
        while let Some(link) = tree.next() {
            tree.accept(&received[&link.hash]).unwrap();
        }
        assert_eq!(tree.into_bytes(), Some(bytes));
    }
}
'''
open(T,"w",encoding="utf-8").write(s)
sub("🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🦀️.rs","pub use protocol::{BlobReference, ByteReference,","pub use protocol::{parse_address_text, BlobReference, ByteReference, ByteTreeReader, ByteTreeWriter,")

# ---- plugin framework ----
P="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
D=P+"/📜️declaration"
N=D+"/🧩️app/🗂️natural-file-and-media-artifacts"
sub(N+"/📦️packages/🦀️rust/Cargo.toml",'semio-framework = { path = "../../../../../../../../../📦️packages/🦀️rust" }\n','semio-framework = { path = "../../../../../../../../../📦️packages/🦀️rust" }\nsemio-framework-blob-port = { path = "../../../../../../../../../🔨️modules/🫙️blob-port/📦️packages/🦀️rust" }\n')
p=N+"/🦀️.rs"
sub(p,"    fn finish(&mut self) -> Result<Option<T>, MediaError>;\n    /// 🧾️ The one notice","""    fn finish(&mut self) -> Result<Option<T>, MediaError>;
    /// ⏳️ Whether the stream takes nothing now, because it waits for something outside the step such as stored blobs. The
    /// decoder asks before every slice and finishing step, then ends its step and comes back at the next one.
    fn waiting(&self) -> bool {
        false
    }
    /// 🧾️ The one notice""")
sub(p,"""        let stream = self.stream.as_mut().ok_or_else(|| refusal("streamed natural decoder lost its parser"))?;
        while self.offset < self.length && !context.should_yield() && !context.is_cancelled() {""","""        let stream = self.stream.as_mut().ok_or_else(|| refusal("streamed natural decoder lost its parser"))?;
        let before = (self.offset, self.steps);
        while self.offset < self.length && !context.should_yield() && !context.is_cancelled() && !stream.waiting() {""")
sub(p,"""            while self.offset < end {
                let slice = match""","""            while self.offset < end && !stream.waiting() {
                let slice = match""")
sub(p,"""        while self.offset == self.length && !context.should_yield() && !context.is_cancelled() {
            context.consume_fuel(1);
            self.steps += 1;""","""        while self.offset == self.length && !context.should_yield() && !context.is_cancelled() && !stream.waiting() {
            context.consume_fuel(1);
            self.steps += 1;""")
sub(p,"""                return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
            }
        }
        Ok(NaturalFileDecodeStep::Progress(self.progress()))""","""                return Ok(NaturalFileDecodeStep::Complete { snapshot, progress: self.progress() });
            }
        }
        if stream.waiting() && before == (self.offset, self.steps) {
            return Ok(NaturalFileDecodeStep::Yield);
        }
        Ok(NaturalFileDecodeStep::Progress(self.progress()))""")
sub(p,"/// 🚰️ Controlled decoder that feeds","""/// 🫙️ A stream that finds the blob mailbox of its app instance current in every call, so that a file may be written to or
/// read from the blob store while it is decoded.
struct LentBlobs<T> {
    mailbox: BlobMailbox,
    stream: Box<dyn NaturalFileStream<T>>,
}

impl<T> LentBlobs<T> {
    fn enter(mailbox: &BlobMailbox) -> BlobScope {
        BlobScope::enter(mailbox.clone(), BlobWaiter::Task(std::task::Waker::noop().clone()))
    }
}

impl<T> NaturalFileStream<T> for LentBlobs<T> {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        let _scope = Self::enter(&self.mailbox);
        self.stream.push(chunk)
    }

    fn finish(&mut self) -> Result<Option<T>, MediaError> {
        let _scope = Self::enter(&self.mailbox);
        self.stream.finish()
    }

    fn waiting(&self) -> bool {
        let _scope = Self::enter(&self.mailbox);
        self.stream.waiting()
    }

    fn take_notice(&mut self) -> Option<NaturalFileNotice> {
        self.stream.take_notice()
    }
}

/// 🫙️ Lends the blob mailbox of `instance` to `stream`.
pub fn lend_blobs<T: 'static>(instance: u32, stream: Box<dyn NaturalFileStream<T>>) -> Box<dyn NaturalFileStream<T>> {
    Box::new(LentBlobs { mailbox: BlobMailbox::of_instance(instance), stream })
}

/// 🚰️ Controlled decoder that feeds""")
sub(p,"use semio_framework::kernel::{Effect, UiDirtyScope};\n","use semio_framework::kernel::{Effect, UiDirtyScope};\nuse semio_framework_blob_port::{BlobMailbox, BlobScope, BlobWaiter};\n")

sub(D+"/📥️natural-file/🦀️.rs","if semio_plugin_decl_app::admit_streamed_natural_decode(&mut job.pending_bytes, &mut job.pending_paged, job.contract, move || stream,","let instance = request.app_instance_id;\n                    if semio_plugin_decl_app::admit_streamed_natural_decode(&mut job.pending_bytes, &mut job.pending_paged, job.contract, move || semio_plugin_decl_app::lend_blobs(instance, stream),")

T=N+"/🧪️tests/🔬️streamed-decode/🦀️.rs"
with open(T,"a",encoding="utf-8") as f:
    f.write('''
/// ⏳️ Refuses to take anything for its first asks, then reads the mailbox it was lent.
struct Slow(std::sync::atomic::AtomicU64, Arc<AtomicUsize>);
impl NaturalFileStream<usize> for Slow {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> {
        assert!(semio_framework_blob_port::BlobScope::current().is_some(), "a lent stream finds its mailbox");
        self.1.fetch_add(chunk.len(), Ordering::Relaxed);
        Ok(())
    }
    fn finish(&mut self) -> Result<Option<usize>, MediaError> { Ok(Some(self.1.load(Ordering::Relaxed))) }
    fn waiting(&self) -> bool { self.0.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |left| left.checked_sub(1)).is_ok() }
}

#[test]
fn a_waiting_stream_takes_nothing_and_is_asked_again_at_the_next_step() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/🔣️.json")).unwrap();
    let row = &law["waiting"];
    let seen = Arc::new(AtomicUsize::new(0));
    let length = row["length"].as_u64().unwrap() as usize;
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8_192, law["sliceBytes"].as_u64().unwrap(), 1 << 25, 7_500, 1, 1);
    let slow = lend_blobs(77, Box::new(Slow(row["refusals"].as_u64().unwrap().into(), seen.clone())));
    let mut cursor = StreamedNaturalDecodeCursor::new(Some(vec![7; length]), None, length, contract, slow);
    let mut caller = caller();
    let mut idle = 0;
    let decoded = loop {
        if let Some(decoded) = step(&mut caller, &mut cursor, row["fuel"].as_u64().unwrap()) { break decoded; }
        assert_eq!(seen.load(Ordering::Relaxed), 0);
        idle += 1;
        assert!(idle < 1_000);
    };
    assert_eq!((decoded, idle > 0), (length, true));
    semio_framework_blob_port::BlobMailbox::release_instance(77);
    caller.retire(grant());
}
''')
sub(N+"/📦️packages/🦀️rust/Cargo.toml",'serde_json = "1.0.140"','serde_json = "1.0.140"')
sub(N+"/🧫️fixtures/🚰️streamed-decode/🔣️.json",'  "declarations": [','  "waiting": { "length": 10000, "fuel": 64, "refusals": 5 },\n  "declarations": [')

# reactor
RT=P+"/⚛️reactor/⏲️tasks"
sub(RT+"/🦀️.rs",'#[path = "🧷️render-bindings/🦀️.rs"]','#[path = "🫙️blobs/🦀️.rs"]\npub mod tasks_blobs;\n#[path = "🧷️render-bindings/🦀️.rs"]')
C=RT+"/📦️packages/🦀️rust/Cargo.toml"
sub(C,"[dependencies]\n",'[dependencies]\nsemio-framework-blob-port = { path = "../../../../../../../../🔨️modules/🫙️blob-port/📦️packages/🦀️rust" }\n')
sub(C,"[dev-dependencies]\n",'[dev-dependencies]\nsemio-framework-hash = { path = "../../../../../../../../🔨️modules/🔏️hash/📦️packages/🦀️rust" }\n')
B=P+"/⚛️reactor/🧬️wit-bridge"
sub(B+"/📦️packages/🦀️rust/Cargo.toml","[dependencies]\n",'[dependencies]\nsemio-plugin-reactor-tasks = { path = "../../../⏲️tasks/📦️packages/🦀️rust" }\n') if "semio-plugin-reactor-tasks" not in open(B+"/📦️packages/🦀️rust/Cargo.toml").read() else None
p=B+"/🪢️bridge/🦀️.rs"
sub(p,"""    let incoming = events.into_iter().next().map(wit_event_to_kernel);
""","""    let incoming = events.into_iter().next().map(wit_event_to_kernel);
    if let Some(semio_framework::kernel::Event::InstanceClose(request)) = &incoming { tasks_blobs::release_blobs(request.lifetime.instance_id); }
    let completed = matches!(incoming, Some(semio_framework::kernel::Event::Completed { .. }));
    tasks_blobs::drive_blobs();
""")
sub(p,"if matches!(result.status, WireStatus::Idle) && event_held() {","if matches!(result.status, WireStatus::Idle) && (event_held() || tasks_blobs::blobs_waiting(completed)) {")

# plugin facade
sub(P+"/🦀️.rs","    NaturalFileStream,\n    NaturalFileNotice,","    NaturalFileStream,\n    lend_blobs,\n    NaturalFileNotice,")
sub(p,"use semio_plugin_reactor_core::ARMED_TIMERS;\n","use semio_plugin_reactor_core::ARMED_TIMERS;\nuse semio_plugin_reactor_tasks::tasks_blobs;\n")

# byte file URLs, the twin of the TypeScript `byteFileUrl`
p=M+"/🧱️byte-reference/🦀️.rs"
sub(p,"fn span(level: u8) -> u64 {",'''/// 🪧️ The scheme under which a scene names a byte file in place of a web address.
pub const BYTE_FILE_URL_SCHEME: &str = "semio-blob:";

/// 🔖️ The URL naming `file`, `semio-blob:` and its reference line; `None` for an inadmissible file.
pub fn byte_file_url(file: &ByteReference) -> Option<String> {
    byte_link(file).ok()?;
    StoredReference::line(&[(*file).into()]).map(|line| format!("{BYTE_FILE_URL_SCHEME}{line}"))
}

/// 👓️ The file a [`byte_file_url`] names; `None` for every other URL.
pub fn parse_byte_file_url(url: &str) -> Option<ByteReference> {
    match StoredReference::parse(url.strip_prefix(BYTE_FILE_URL_SCHEME)?)?.as_slice() {
        [StoredReference::Bytes(file)] => Some(*file),
        _ => None,
    }
}

fn span(level: u8) -> u64 {''')
p=M+"/🧱️byte-reference/🧪️tests/🦀️.rs"
s=open(p,encoding="utf-8").read().rstrip("\n")+'''

#[test]
fn a_scene_names_a_file_by_one_url_form() {
    let fixture = fixture();
    for row in fixture["urls"].as_array().expect("urls") {
        let file = ByteReference { root: parse_address_text(row["file"]["root"].as_str().expect("root")).expect("address"), byte_size: row["file"]["byteSize"].as_u64().expect("size") };
        let url = row["url"].as_str().expect("url");
        assert_eq!(byte_file_url(&file).as_deref(), Some(url));
        assert_eq!(parse_byte_file_url(url), Some(file));
    }
    for url in fixture["refusedUrls"].as_array().expect("refused urls") {
        assert_eq!(parse_byte_file_url(url.as_str().expect("url")), None, "{url}");
    }
}
'''
open(p,"w",encoding="utf-8").write(s)
for p in [M+"/🦀️.rs",R+"/📦️packages/🦀️rust/🦀️.rs"]:
    s=open(p,encoding="utf-8").read()
    s=s.replace("byte_link, byte_links, parse_address_text,","byte_file_url, byte_link, byte_links, parse_address_text, parse_byte_file_url,").replace("BYTE_CHUNK_BYTES, BYTE_FILE_MAXIMUM_BYTES,","BYTE_CHUNK_BYTES, BYTE_FILE_MAXIMUM_BYTES, BYTE_FILE_URL_SCHEME,")
    open(p,"w",encoding="utf-8").write(s)


# the new source files, kept here until the patch is applied
import os as _os
for _path, _text in {'🧰️framework/🔨️modules/📡️replication/🎮️mutation/🔗️stored-link/🦀️.rs': "//! 🔗️ The blob trees behind the stored references of an operation, the twin of `🟦️.ts`: an image is a tile tree, a byte\n//! file a byte tree, and every transfer walks both the same way.\n\nuse crate::{byte_link, byte_links, ByteTreeKind, ByteTreeLink, StoredReference};\nuse semio_framework_pixels_tiles::{blob_links, image_link, TileBlobKind, TileLink, TiledImageRef};\n\n/// 🔗️ One named blob of an image or of a byte file, and what it has to be.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]\npub enum StoredLink {\n    Tile(TileLink),\n    Bytes(ByteTreeLink),\n}\n\nimpl From<TileLink> for StoredLink {\n    fn from(link: TileLink) -> Self {\n        Self::Tile(link)\n    }\n}\n\nimpl From<ByteTreeLink> for StoredLink {\n    fn from(link: ByteTreeLink) -> Self {\n        Self::Bytes(link)\n    }\n}\n\nimpl StoredLink {\n    /// 🌲️ The link to the root of the tree `reference` names; `None` for an inadmissible byte file.\n    pub fn root(reference: &StoredReference) -> Option<Self> {\n        match reference {\n            StoredReference::Image(image) => Some(Self::Tile(image_link(&TiledImageRef { width: image.width, height: image.height, root: image.root }))),\n            StoredReference::Bytes(file) => byte_link(file).ok().map(Self::Bytes),\n        }\n    }\n\n    /// 👁️ The roots every canonical reference line names; `None` when one line is not canonical.\n    pub fn roots<'a>(lines: impl IntoIterator<Item = &'a str>) -> Option<Vec<Self>> {\n        lines.into_iter().try_fold(Vec::new(), |mut roots, line| {\n            for reference in StoredReference::parse(line)? {\n                roots.push(Self::root(&reference)?);\n            }\n            Some(roots)\n        })\n    }\n\n    /// 🔏️ The address of the blob.\n    pub fn hash(&self) -> [u8; 32] {\n        match self {\n            Self::Tile(link) => link.hash,\n            Self::Bytes(link) => link.hash,\n        }\n    }\n\n    /// 🍃️ Whether the blob names no other blob, so that a walk need not read it.\n    pub fn is_leaf(&self) -> bool {\n        matches!(self, Self::Tile(TileLink { kind: TileBlobKind::Tile { .. }, .. }) | Self::Bytes(ByteTreeLink { kind: ByteTreeKind::Chunk { .. }, .. }))\n    }\n\n    /// 🚶️ The blobs `bytes` name if they are the blob this link asks for; `None` otherwise.\n    pub fn children(&self, bytes: &[u8]) -> Option<Vec<Self>> {\n        match self {\n            Self::Tile(link) => blob_links(link, bytes).ok().map(|links| links.into_iter().map(Self::Tile).collect()),\n            Self::Bytes(link) => byte_links(link, bytes).ok().map(|links| links.into_iter().map(Self::Bytes).collect()),\n        }\n    }\n}\n", '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/⏲️tasks/\U0001fad9️blobs/🦀️.rs': '//! \U0001fad9️ The blob side of every app instance of this actor: each instance owns a `BlobMailbox`, and every reactor turn sends\n//! what it asks for through the instance\'s `Host` and gives the answers back.\n\nuse crate::tasks_extension_continuation::host_for_instance;\nuse semio_framework::{Fault, MediaClass, MediaForm, MediaType};\nuse semio_framework_blob_port::{address, BlobDriver, BlobMailbox, BlobRequest};\nuse semio_plugin_actor_host::Host;\nuse std::collections::BTreeMap;\nuse std::future::Future;\nuse std::pin::Pin;\nuse std::task::{Context, Waker};\n\n/// 🚦️ Host calls one instance has under way at once.\npub const BLOB_CALLS_PER_INSTANCE: usize = 8;\n\ntype Call = Pin<Box<dyn Future<Output = Result<Vec<u8>, Fault>>>>;\n\nsemio_plugin_abi::component_persistent_local! {\n    static DRIVERS: std::cell::RefCell<BTreeMap<u32, BlobDriver<Call>>> = std::cell::RefCell::new(BTreeMap::new());\n}\n\nfn call(host: Host, request: BlobRequest) -> Call {\n    match request {\n        BlobRequest::Write { bytes, .. } => Box::pin(async move { host.blob_write(MediaType { class: MediaClass::Data, form: MediaForm::Value }, bytes.to_vec()).await }),\n        BlobRequest::Load { hash } => Box::pin(async move { host.blob_load(address(&hash)).await }),\n    }\n}\n\n/// 🔁️ One turn of every instance: takes the answers that are in, then sends what may run.\npub fn drive_blobs() {\n    let mut context = Context::from_waker(Waker::noop());\n    DRIVERS.with(|drivers| {\n        let mut drivers = drivers.borrow_mut();\n        for (instance, mailbox) in BlobMailbox::instances() {\n            drivers.entry(instance).or_default().turn(&mailbox, BLOB_CALLS_PER_INSTANCE, &mut context, |request| call(host_for_instance(instance), request.clone()));\n        }\n    });\n}\n\n/// ⏭️ Whether another turn is needed: a request waits for a free call, or a host reply just arrived for a call under way.\npub fn blobs_waiting(completed: bool) -> bool {\n    DRIVERS.with(|drivers| {\n        let drivers = drivers.borrow();\n        BlobMailbox::instances().into_iter().any(|(instance, mailbox)| {\n            let under_way = drivers.get(&instance).map_or(0, BlobDriver::under_way);\n            (completed && under_way > 0) || (under_way < BLOB_CALLS_PER_INSTANCE && mailbox.has_requests())\n        })\n    })\n}\n\n/// 🚮️ Drops the mailbox and the calls of a closed instance.\npub fn release_blobs(instance: u32) {\n    BlobMailbox::release_instance(instance);\n    DRIVERS.with(|drivers| {\n        drivers.borrow_mut().remove(&instance);\n    });\n}\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;\n', '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/⏲️tasks/\U0001fad9️blobs/🧪️tests/🦀️.rs': '//! 🧪️ An instance owns and drives its mailbox: writes and loads leave as host effects and the replies land in the mailbox.\n\nuse super::*;\nuse crate::tasks_extension_continuation::drain_queued_effects;\nuse semio_framework::kernel::Effect;\nuse semio_framework_blob_port::BlobState;\n\nconst INSTANCE: u32 = 4_711;\n\nfn hash(bytes: &[u8]) -> [u8; 32] {\n    *semio_framework_hash::hash(bytes).as_bytes()\n}\n\n#[test]\nfn a_turn_sends_the_instances_requests_and_a_later_turn_takes_the_replies() {\n    let mailbox = BlobMailbox::of_instance(INSTANCE);\n    let (written, absent) = (hash(b"written"), hash(b"absent"));\n    mailbox.write(written, b"written".to_vec());\n    assert!(matches!(mailbox.read(absent, None), BlobState::Pending));\n    assert!(blobs_waiting(false), "queued requests need a turn");\n    drive_blobs();\n    let effects = drain_queued_effects(INSTANCE);\n    assert_eq!(effects.len(), 2);\n    assert!(!blobs_waiting(false) && blobs_waiting(true), "only a reply needs the next turn");\n    for effect in effects {\n        match effect {\n            Effect::BlobWrite { req, bytes, .. } => crate::REGISTRY.with(|registry| registry.resolve(req, Ok(address(&hash(&bytes)).into_bytes()))),\n            Effect::BlobLoad { req, .. } => crate::REGISTRY.with(|registry| registry.resolve(req, Err(Fault::new(semio_framework::FaultOrigin::Framework, semio_framework::FaultCode::new("blob.absent"), "absent")))),\n            other => panic!("unexpected effect {other:?}"),\n        }\n    }\n    drive_blobs();\n    assert_eq!(mailbox.backlog(), 0);\n    assert!(matches!(mailbox.read(absent, None), BlobState::Missing));\n    release_blobs(INSTANCE);\n    assert_eq!(BlobMailbox::of_instance(INSTANCE).backlog(), 0);\n    release_blobs(INSTANCE);\n}\n'}.items():
    _os.makedirs(_os.path.dirname(_path), exist_ok=True)
    open(_path, "w", encoding="utf-8").write(_text)

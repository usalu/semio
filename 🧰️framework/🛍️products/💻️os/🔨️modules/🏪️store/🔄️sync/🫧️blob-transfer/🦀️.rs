//! 🫧️ The blob side of one hub document socket, without IO: what to ask and send so that the hub holds every image an
//! edit names, and what to ask so that this device holds every image another replica's edit names. Both walk the tile
//! trees, move in bounded turns and resume by asking again. TypeScript twin `👷️worker/🫧️blob-transfer`, shared scenario
//! `🧪️tests/🧫️fixtures`.

use semio_framework_pixels_tiles::{blob_links, image_link, unwrap_blob, wrap_blob, TileBlobKind, TileEncoding, TileLink, TiledImageRef};
use semio_framework_replication_mutation::{byte_link, byte_links, ByteTreeLink};
use semio_framework_value_derive::{FromValue, ToValue};
use semio_os_spr::{BlobAddress, BlobEncoding, BlobReply, BlobRequest, ImageReference, MutationEnvelope, StoredReference, BLOB_GET_MAXIMUM, BLOB_QUERY_MAXIMUM, ENVELOPE_REFERENCES_MAXIMUM_BYTES};
use std::collections::{HashMap, HashSet, VecDeque};

/// 🚦️ Blobs sent and not yet answered at once.
pub const BLOB_UPLOAD_WINDOW: usize = 8;
/// 👣️ Blobs of a tree read in one turn.
pub const BLOB_WALK_TURN: usize = 256;
/// 📏️ References one canonical line always has room for: the longest one is 86 bytes and a separator.
const REFERENCES_PER_LINE: usize = (ENVELOPE_REFERENCES_MAXIMUM_BYTES + 1) / 87;

/// 📊️ How far an upload is: blobs the hub holds of the blobs the waiting edits name.
#[derive(Clone, Debug, Default, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct BlobUploadStatus {
    pub completed: usize,
    pub total: usize,
    pub sent_bytes: u64,
    pub paused: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
}

/// ⛔️ Why a transfer cannot go on as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BlobTransferFault {
    /// 📭️ A blob an edit names is not on this device.
    Missing(BlobAddress),
    /// 🌳️ A blob is not what the tree naming it holds there, or does not hash to its address.
    Malformed(BlobAddress),
    /// 🙅️ The hub refused a blob with this code.
    Refused(BlobAddress, String),
    /// 🔤️ A line of image references that cannot be read; it is never read as naming no images.
    Unreadable,
}

impl BlobTransferFault {
    /// 🏷️ The stable code a shell words.
    pub fn code(&self) -> &str {
        match self {
            Self::Missing(_) => "blob.missing",
            Self::Malformed(_) => "blob.hash-mismatch",
            Self::Refused(_, code) => code,
            Self::Unreadable => "blob.references-unreadable",
        }
    }
}

/// ✍️ `references` as canonical lines: sorted, without repeats, as many lines as they need.
pub fn image_reference_lines(references: &[ImageReference]) -> Vec<String> {
    let mut sorted = references.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    sorted.chunks(REFERENCES_PER_LINE).filter_map(|chunk| StoredReference::line(&chunk.iter().copied().map(StoredReference::Image).collect::<Vec<_>>())).collect()
}

/// 👁️ The images every line names, byte files left out; one line that is not canonical refuses them all.
pub fn parse_image_reference_lines(lines: &[String]) -> Result<Vec<ImageReference>, BlobTransferFault> {
    lines.iter().try_fold(Vec::new(), |mut references, line| {
        let stored = StoredReference::parse(line).ok_or(BlobTransferFault::Unreadable)?;
        references.extend(stored.into_iter().filter_map(|reference| match reference {
            StoredReference::Image(image) => Some(image),
            StoredReference::Bytes(_) => None,
        }));
        Ok(references)
    })
}

/// 🖼️ The roots of the images `envelopes` name; a line that cannot be read refuses them all.
pub fn envelope_image_links<'a>(envelopes: impl IntoIterator<Item = &'a MutationEnvelope>) -> Result<Vec<TileLink>, BlobTransferFault> {
    let mut links = Vec::new();
    for envelope in envelopes {
        let references = envelope.image_references().ok_or(BlobTransferFault::Unreadable)?;
        links.extend(references.into_iter().map(|image| image_link(&TiledImageRef { width: image.width, height: image.height, root: image.root })));
    }
    Ok(links)
}

/// 🔗️ An authenticated image or byte-file tree link awaiting upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UploadLink { Image(TileLink), Bytes(ByteTreeLink) }

impl UploadLink {
    /// 🏷️ The content address named by this link.
    pub fn hash(self) -> BlobAddress { match self { Self::Image(link) => link.hash, Self::Bytes(link) => link.hash } }
}

/// 🌳️ Every stored root named by the envelopes, refusing malformed references.
pub fn envelope_upload_links<'a>(envelopes: impl IntoIterator<Item = &'a MutationEnvelope>) -> Result<Vec<UploadLink>, BlobTransferFault> {
    let mut links = Vec::new();
    for envelope in envelopes {
        for reference in envelope.stored_references().ok_or(BlobTransferFault::Unreadable)? {
            links.push(match reference {
                StoredReference::Image(image) => UploadLink::Image(image_link(&TiledImageRef { width: image.width, height: image.height, root: image.root })),
                StoredReference::Bytes(file) => UploadLink::Bytes(byte_link(&file).map_err(|_| BlobTransferFault::Unreadable)?),
            });
        }
    }
    Ok(links)
}

/// 🌲️ The link a blob nobody described stands for when it is the root of an image: its bytes name the extent, so the whole
/// tree behind it can be fetched at once.
fn root_link(hash: BlobAddress, bytes: &[u8]) -> Option<TileLink> {
    let header = bytes.strip_prefix(b"SMTR\x01")?;
    let extent = |at: usize| header.get(at..at + 4).and_then(|word| word.try_into().ok()).map(u32::from_le_bytes);
    let link = image_link(&TiledImageRef { width: extent(0)?, height: extent(4)?, root: hash });
    blob_links(&link, bytes).is_ok().then_some(link)
}

/// 📤️ Brings the blobs behind the added roots to the hub.
#[derive(Debug, Default)]
pub struct BlobUpload {
    walk: Vec<UploadLink>,
    seen: HashSet<UploadLink>,
    named: HashSet<BlobAddress>,
    unasked: VecDeque<BlobAddress>,
    asked: Option<(u64, Vec<BlobAddress>)>,
    absent: VecDeque<BlobAddress>,
    flying: HashMap<BlobAddress, u64>,
    held: usize,
    sent_bytes: u64,
    next_request: u64,
}

impl BlobUpload {
    /// ➕️ Names images. A finished upload that hears of a new one forgets what it did, so the hub is asked again;
    /// naming only known ones again changes nothing.
    pub fn add(&mut self, links: impl IntoIterator<Item = TileLink>) {
        self.add_stored(links.into_iter().map(UploadLink::Image));
    }

    /// 📦️ Adds byte-file roots to the same acknowledgement gate.
    #[cfg(test)]
    fn add_bytes(&mut self, links: impl IntoIterator<Item = ByteTreeLink>) {
        self.add_stored(links.into_iter().map(UploadLink::Bytes));
    }

    /// 🌳️ Adds typed roots to the acknowledgement gate.
    pub fn add_stored(&mut self, links: impl IntoIterator<Item = UploadLink>) {
        let links: Vec<_> = links.into_iter().collect();
        if self.complete() && links.iter().any(|link| !self.seen.contains(link)) { self.reset(); }
        for link in links { if self.seen.insert(link) { self.walk.push(link); } }
    }

    /// 🧹️ Forgets everything but the request counter.
    pub fn reset(&mut self) {
        *self = Self { next_request: self.next_request, ..Self::default() };
    }

    /// ✅️ Whether the hub holds everything named.
    pub fn complete(&self) -> bool {
        self.walk.is_empty() && self.unasked.is_empty() && self.asked.is_none() && self.absent.is_empty() && self.flying.is_empty()
    }

    /// 🔁️ Whether another turn would do something without a reply.
    pub fn busy(&self) -> bool {
        !self.walk.is_empty()
    }

    /// 📊️ The progress of the upload.
    pub fn status(&self, paused: bool) -> BlobUploadStatus {
        BlobUploadStatus { completed: self.held, total: self.named.len(), sent_bytes: self.sent_bytes, paused, fault: None }
    }

    /// 👣️ One bounded turn: reads part of the trees from `load`, then answers the frames that are due now.
    pub fn advance(&mut self, load: &mut dyn FnMut(&BlobAddress) -> Option<Vec<u8>>) -> Result<Vec<BlobRequest>, BlobTransferFault> {
        for _ in 0..BLOB_WALK_TURN {
            let Some(link) = self.walk.last().copied() else { break };
            let hash = link.hash();
            let children: Vec<UploadLink> = match link {
                UploadLink::Image(link) if matches!(link.kind, TileBlobKind::Tile { .. }) => Vec::new(),
                UploadLink::Image(link) => {
                    let bytes = load(&hash).ok_or(BlobTransferFault::Missing(hash))?;
                    blob_links(&link, &bytes).map_err(|_| BlobTransferFault::Malformed(hash))?.into_iter().map(UploadLink::Image).collect()
                }
                UploadLink::Bytes(link) => {
                    let bytes = load(&hash).ok_or(BlobTransferFault::Missing(hash))?;
                    byte_links(&link, &bytes).map_err(|_| BlobTransferFault::Malformed(hash))?.into_iter().map(UploadLink::Bytes).collect()
                }
            };
            self.walk.pop();
            if self.named.insert(hash) { self.unasked.push_back(hash); }
            for child in children {
                if self.seen.insert(child) {
                    self.walk.push(child);
                }
            }
        }
        let mut frames = Vec::new();
        if !self.walk.is_empty() {
            return Ok(frames);
        }
        if self.asked.is_none() && !self.unasked.is_empty() {
            let hashes: Vec<BlobAddress> = self.unasked.drain(..self.unasked.len().min(BLOB_QUERY_MAXIMUM)).collect();
            self.next_request += 1;
            self.asked = Some((self.next_request, hashes.clone()));
            frames.push(BlobRequest::Query { request: self.next_request, hashes });
        }
        while self.flying.len() < BLOB_UPLOAD_WINDOW {
            let Some(hash) = self.absent.front().copied() else { break };
            let bytes = load(&hash).ok_or(BlobTransferFault::Missing(hash))?;
            let (encoding, stored) = wrap_blob(&bytes);
            let encoding = match encoding {
                TileEncoding::Raw => BlobEncoding::Raw,
                TileEncoding::Deflate => BlobEncoding::Deflate,
            };
            self.absent.pop_front();
            self.flying.insert(hash, stored.len() as u64);
            frames.push(BlobRequest::Put { hash, encoding, bytes: stored });
        }
        Ok(frames)
    }

    /// 📬️ Takes one reply; replies to nothing asked here are ignored.
    pub fn receive(&mut self, reply: &BlobReply) -> Result<(), BlobTransferFault> {
        match reply {
            BlobReply::Missing { request, hashes } => {
                if let Some((_, asked)) = self.asked.take_if(|(asked, _)| *asked == *request) {
                    let lacking: HashSet<&BlobAddress> = hashes.iter().collect();
                    for hash in asked {
                        if lacking.contains(&hash) {
                            self.absent.push_back(hash);
                        } else {
                            self.held += 1;
                        }
                    }
                }
            }
            BlobReply::Ack { hash } => {
                if let Some(bytes) = self.flying.remove(hash) {
                    self.held += 1;
                    self.sent_bytes += bytes;
                }
            }
            BlobReply::Refused { hash, code } => {
                if self.flying.remove(hash).is_some() {
                    self.absent.push_front(*hash);
                    return Err(BlobTransferFault::Refused(*hash, code.clone()));
                }
            }
            BlobReply::Data { .. } | BlobReply::Absent { .. } => {}
        }
        Ok(())
    }

    /// 🔌️ A lost socket: everything unanswered is asked again, so what arrived is not sent twice.
    pub fn reconnect(&mut self) {
        if let Some((_, asked)) = self.asked.take() {
            self.unasked.extend(asked);
        }
        self.unasked.extend(self.flying.drain().map(|(hash, _)| hash));
        self.unasked.extend(self.absent.drain(..));
    }
}

/// 📥️ Brings the blobs behind the added roots to this device.
#[derive(Debug, Default)]
pub struct BlobFetch {
    queue: VecDeque<(BlobAddress, Option<UploadLink>)>,
    seen: HashSet<(BlobAddress, Option<UploadLink>)>,
    flying: HashMap<BlobAddress, Vec<Option<UploadLink>>>,
    absent: usize,
}

impl BlobFetch {
    /// ➕️ Names images to hold.
    pub fn add(&mut self, links: impl IntoIterator<Item = TileLink>) {
        self.add_stored(links.into_iter().map(UploadLink::Image));
    }

    /// 🌳️ Names typed roots to hold and validate.
    pub fn add_stored(&mut self, links: impl IntoIterator<Item = UploadLink>) {
        for link in links { self.push(link.hash(), Some(link)); }
    }

    /// ➕️ Names single blobs a guest asked for and nobody described.
    pub fn want(&mut self, hashes: impl IntoIterator<Item = BlobAddress>) {
        for hash in hashes {
            self.seen.remove(&(hash, None));
            self.push(hash, None);
        }
    }

    fn push(&mut self, hash: BlobAddress, link: Option<UploadLink>) {
        if self.seen.insert((hash, link)) {
            self.queue.push_back((hash, link));
        }
    }

    pub fn complete(&self) -> bool {
        self.queue.is_empty() && self.flying.is_empty()
    }

    /// ❓️ Whether a reply for `hash` belongs here.
    pub fn awaits(&self, hash: &BlobAddress) -> bool {
        self.flying.contains_key(hash)
    }

    /// 🔁️ Whether another turn would do something without a reply.
    pub fn busy(&self) -> bool {
        self.flying.is_empty() && !self.queue.is_empty()
    }

    /// 📭️ Blobs the hub does not hold.
    pub fn absent(&self) -> usize {
        self.absent
    }

    fn children(link: Option<UploadLink>, hash: BlobAddress, bytes: &[u8]) -> Result<Vec<UploadLink>, BlobTransferFault> {
        match link.or_else(|| root_link(hash, bytes).map(UploadLink::Image)) {
            Some(UploadLink::Image(link)) => Ok(blob_links(&link, bytes).map_err(|_| BlobTransferFault::Malformed(hash))?.into_iter().map(UploadLink::Image).collect()),
            Some(UploadLink::Bytes(link)) => Ok(byte_links(&link, bytes).map_err(|_| BlobTransferFault::Malformed(hash))?.into_iter().map(UploadLink::Bytes).collect()),
            None => Ok(Vec::new()),
        }
    }

    fn expand(&mut self, link: Option<UploadLink>, hash: BlobAddress, bytes: &[u8]) -> Result<(), BlobTransferFault> {
        for child in Self::children(link, hash, bytes)? { self.push(child.hash(), Some(child)); }
        Ok(())
    }

    /// 👣️ One bounded turn: walks what `load` already holds and answers the next fetch, one at a time.
    pub fn advance(&mut self, load: &mut dyn FnMut(&BlobAddress) -> Option<Vec<u8>>) -> Result<Option<BlobRequest>, BlobTransferFault> {
        if !self.flying.is_empty() {
            return Ok(None);
        }
        let mut hashes = Vec::new();
        for _ in 0..BLOB_WALK_TURN {
            if hashes.len() == BLOB_GET_MAXIMUM {
                break;
            }
            let Some((hash, link)) = self.queue.pop_front() else { break };
            if let Some(links) = self.flying.get_mut(&hash) {
                links.push(link);
                continue;
            }
            match load(&hash) {
                Some(bytes) => self.expand(link, hash, &bytes)?,
                None => {
                    self.flying.insert(hash, vec![link]);
                    hashes.push(hash);
                }
            }
        }
        Ok((!hashes.is_empty()).then_some(BlobRequest::Get { hashes }))
    }

    /// 📬️ Takes one reply; `store` keeps a blob that hashes to its address.
    pub fn receive(&mut self, reply: &BlobReply, store: &mut dyn FnMut(&BlobAddress, &[u8])) -> Result<(), BlobTransferFault> {
        match reply {
            BlobReply::Data { hash, encoding, bytes } => {
                let Some(links) = self.flying.remove(hash) else { return Ok(()) };
                let encoding = match encoding {
                    BlobEncoding::Raw => TileEncoding::Raw,
                    BlobEncoding::Deflate => TileEncoding::Deflate,
                };
                let raw = unwrap_blob(encoding, bytes, hash).map_err(|_| BlobTransferFault::Malformed(*hash))?;
                let children = links.into_iter().map(|link| Self::children(link, *hash, &raw)).collect::<Result<Vec<_>, _>>()?;
                store(hash, &raw);
                for child in children.into_iter().flatten() { self.push(child.hash(), Some(child)); }
            }
            BlobReply::Absent { hash } => {
                if self.flying.remove(hash).is_some() {
                    self.absent += 1;
                }
            }
            BlobReply::Refused { hash, code } => {
                if self.flying.remove(hash).is_some() {
                    return Err(BlobTransferFault::Refused(*hash, code.clone()));
                }
            }
            BlobReply::Missing { .. } | BlobReply::Ack { .. } => {}
        }
        Ok(())
    }

    /// 🔌️ A lost socket: the unanswered fetch is asked again.
    pub fn reconnect(&mut self) {
        for (hash, links) in self.flying.drain() {
            self.queue.extend(links.into_iter().map(|link| (hash, link)));
        }
    }
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

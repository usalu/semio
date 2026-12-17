//! 🗺️ Owns one native actor's authenticated snapshot raster plan and page frontier.
use serde_json::Value;
use std::collections::BTreeMap;

const MAX_ROOTS: usize = 1024;
const MAX_SIZE: u64 = 268_435_456;
const MAX_OPERATION: u64 = 9_007_199_254_740_991;
const FOLDER_OPERATION: u64 = 1 << 62;
const BODY: u64 = 65_480;
type Digest = [u8; 32];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Root { pub digest: Digest, pub size: u64, pub pages: u32 }
impl Root {
    pub(super) fn valid(self) -> bool { self.size <= MAX_SIZE && u64::from(self.pages) == self.size.div_ceil(BODY).max(1) }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Refusal { Packet, Operation, Roots, Unready, Busy, Page, Stale }

fn integer(value: &Value, low: u64, high: u64) -> Result<u64, Refusal> {
    let count = value.as_f64().filter(|n| n.fract() == 0.0 && *n >= low as f64 && *n <= high as f64)
        .ok_or(Refusal::Packet)?;
    Ok(count as u64)
}

pub fn digest(text: &str) -> Result<Digest, Refusal> {
    if text.len() != 64 { return Err(Refusal::Packet); }
    let hex = |byte| match byte {
        b'0'..=b'9' => Ok(byte - b'0'),
        b'a'..=b'f' => Ok(byte - b'a' + 10),
        _ => Err(Refusal::Packet),
    };
    let mut result = [0; 32];
    for (out, chunk) in result.iter_mut().zip(text.as_bytes().chunks_exact(2)) {
        *out = hex(chunk[0])? * 16 + hex(chunk[1])?;
    }
    Ok(result)
}

enum Packet { Root(usize, Root), Complete(usize), Close }
fn archive_operation(value: u64) -> bool {
    (1..=MAX_OPERATION).contains(&value) || (FOLDER_OPERATION + 1..FOLDER_OPERATION * 2).contains(&value)
}

fn packet(raw: &str, archive: bool) -> Result<(u64, Packet), Refusal> {
    if raw.len() > 256 { return Err(Refusal::Packet); }
    let value: Value = serde_json::from_str(raw).map_err(|_| Refusal::Packet)?;
    let fields = value.as_object().ok_or(Refusal::Packet)?;
    let operation = &value["operation"];
    let operation = match operation.as_str() {
        Some(text) if archive => {
            let number: u64 = text.parse().map_err(|_| Refusal::Packet)?;
            if number <= FOLDER_OPERATION || !archive_operation(number) || number.to_string() != text {
                return Err(Refusal::Packet);
            }
            number
        }
        _ => integer(operation, 1, MAX_OPERATION)?,
    };
    let packet = match (value["kind"].as_str(), fields.len()) {
        (Some("root"), 6) => {
            let ordinal = integer(&value["ordinal"], 0, MAX_ROOTS as u64 - 1)? as usize;
            let root = Root { digest: digest(value["root"].as_str().ok_or(Refusal::Packet)?)?,
                size: integer(&value["size"], 0, MAX_SIZE)?, pages: integer(&value["pages"], 1, 4100)? as u32 };
            if !root.valid() { return Err(Refusal::Packet); }
            Packet::Root(ordinal, root)
        }
        (Some("complete"), 3) => Packet::Complete(integer(&value["roots"], 0, MAX_ROOTS as u64)? as usize),
        (Some("close"), 2) => Packet::Close,
        _ => return Err(Refusal::Packet),
    };
    Ok((operation, packet))
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Frontier { root: Root, digest: Digest, index: u32 }

/// 🪪️ A worker may return bytes only to this page crossing and exact scope.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct PageRead { operation: u64, request: u64, advancing: bool, page: Frontier }
impl PageRead {
    pub fn digest(self) -> Digest { self.page.digest }
    pub fn extent(self) -> usize {
        56 + (self.page.root.size - u64::from(self.page.index) * BODY).min(BODY) as usize
    }
    pub fn verify(self, bytes: &[u8]) -> Result<PageReceipt, Refusal> {
        let page = self.page;
        let extent = self.extent();
        if bytes.len() != extent || &bytes[..4] != b"SPB1" ||
            u32::from_be_bytes(bytes[4..8].try_into().unwrap()) != page.index ||
            u32::from_be_bytes(bytes[8..12].try_into().unwrap()) != page.root.pages ||
            u64::from_be_bytes(bytes[12..20].try_into().unwrap()) != page.root.size ||
            u32::from_be_bytes(bytes[20..24].try_into().unwrap()) as usize != extent - 56 ||
            semio_framework_hash::Hasher::new().update(bytes).finalize().as_bytes() != &page.digest {
            return Err(Refusal::Page);
        }
        let next: Digest = bytes[24..56].try_into().unwrap();
        if (page.index + 1 == page.root.pages) != (next == [0; 32]) { return Err(Refusal::Page); }
        Ok(PageReceipt { read: self, next })
    }
}

/// 🔐️ Binds a checked page to its issue token without retaining its body.
pub struct PageReceipt { read: PageRead, next: Digest }

struct Scope {
    operation: u64,
    ordered_roots: Vec<Root>,
    by_digest: BTreeMap<Digest, usize>,
    complete: bool,
    traversals: usize,
    frontier: Option<Frontier>,
    prior: Option<Frontier>,
    pending: Option<PageRead>,
}

impl Scope {
    fn open(operation: u64) -> Self {
        Self { operation, ordered_roots: Vec::new(), by_digest: BTreeMap::new(), complete: false,
            traversals: 0, frontier: None, prior: None, pending: None }
    }

    fn record(&mut self, ordinal: usize, root: Root) -> Result<(), Refusal> {
        if self.complete { return Err(Refusal::Roots); }
        if let Some(&index) = self.by_digest.get(&root.digest) {
            if index != ordinal || self.ordered_roots[index] != root { return Err(Refusal::Roots); }
        } else {
            if ordinal != self.ordered_roots.len() { return Err(Refusal::Roots); }
            self.by_digest.insert(root.digest, ordinal);
            self.ordered_roots.push(root);
        }
        Ok(())
    }

    fn begin_root(&mut self, digest: Digest) -> Result<(), Refusal> {
        if self.frontier.is_some() { return Ok(()); }
        let Some(&index) = self.by_digest.get(&digest) else { return Ok(()) };
        if self.traversals == MAX_ROOTS { return Err(Refusal::Roots); }
        let root = self.ordered_roots[index];
        self.frontier = Some(Frontier { root, digest, index: 0 });
        self.prior = None;
        self.traversals += 1;
        Ok(())
    }
}

/// 🧾️ Tracks only receipts explicitly proved by this enrolled actor's durable custody owner.
#[derive(Default)]
pub struct NativeSnapshotScope {
    known: BTreeMap<Digest, Root>,
    highest: u64,
    requests: u64,
    active: Option<Scope>,
}

impl NativeSnapshotScope {
    pub fn pending(&self, request: PageRead) -> bool { self.active.as_ref().is_some_and(|scope| scope.pending == Some(request)) }

    pub fn operation(&self) -> Option<u64> { self.active.as_ref().map(|scope| scope.operation) }

    pub fn remember(&mut self, roots: &[Root]) -> Result<(), Refusal> {
        let mut additional = BTreeMap::new();
        if roots.len() > MAX_ROOTS { return Err(Refusal::Roots); }
        for &root in roots {
            if !root.valid() || self.known.get(&root.digest).or_else(|| additional.get(&root.digest))
                .is_some_and(|earlier| *earlier != root) { return Err(Refusal::Roots); }
            if !self.known.contains_key(&root.digest) { additional.insert(root.digest, root); }
        }
        if self.known.len() + additional.len() > MAX_ROOTS { return Err(Refusal::Roots); }
        self.known.append(&mut additional);
        Ok(())
    }

    pub fn accept(&mut self, raw: &str) -> Result<(), Refusal> {
        let (operation, packet) = packet(raw, false)?;
        if let Packet::Close = packet {
            if operation < self.highest || self.active.as_ref().is_some_and(|scope| scope.operation != operation) {
                return Err(Refusal::Operation);
            }
            self.highest = operation;
            self.active = None;
            return Ok(());
        }
        if self.active.is_none() {
            if operation <= self.highest { return Err(Refusal::Operation); }
            self.highest = operation;
            self.active = Some(Scope::open(operation));
        }
        let scope = self.active.as_mut().unwrap();
        if scope.operation != operation { return Err(Refusal::Operation); }
        match packet {
            Packet::Root(ordinal, root) => scope.record(ordinal, root)?,
            Packet::Complete(count) => {
                if count != scope.ordered_roots.len() ||
                    scope.ordered_roots.iter().any(|root| self.known.get(&root.digest) != Some(root)) {
                    return Err(Refusal::Roots);
                }
                scope.complete = true;
            }
            Packet::Close => unreachable!(),
        }
        Ok(())
    }

    pub fn begin(&mut self, digest: Digest) -> Result<PageRead, Refusal> {
        let scope = self.active.as_mut().filter(|scope| scope.complete).ok_or(Refusal::Unready)?;
        if scope.pending.is_some() { return Err(Refusal::Busy); }
        scope.begin_root(digest)?;
        let forward = scope.frontier.filter(|next| next.digest == digest);
        let page = forward.or_else(|| scope.prior.filter(|prior| prior.digest == digest)).ok_or(Refusal::Page)?;
        self.requests = self.requests.checked_add(1).ok_or(Refusal::Busy)?;
        let read = PageRead { operation: scope.operation, request: self.requests, advancing: forward.is_some(), page };
        scope.pending = Some(read);
        Ok(read)
    }

    pub fn fail(&mut self, read: PageRead) -> Result<(), Refusal> {
        let scope = self.active.as_mut().filter(|scope| scope.pending == Some(read)).ok_or(Refusal::Stale)?;
        scope.pending = None;
        Ok(())
    }

    pub fn complete(&mut self, receipt: PageReceipt) -> Result<(), Refusal> {
        let read = receipt.read;
        self.fail(read)?;
        if read.advancing {
            let scope = self.active.as_mut().ok_or(Refusal::Stale)?;
            let index = read.page.index + 1;
            scope.prior = Some(read.page);
            scope.frontier = (index != read.page.root.pages)
                .then_some(Frontier { root: read.page.root, digest: receipt.next, index });
        }
        Ok(())
    }
}

/// 📎️ Pins the guest's complete root list to the one load command that owns a staged archive.
pub struct NativeArchivePlan { scope: Scope, position: usize, requests: u64 }

pub enum ArchivePlanTurn<'a> { Root, Verify(&'a [Root]), Verified }

impl NativeArchivePlan {
    pub fn new(operation: u64) -> Result<Self, Refusal> {
        if !archive_operation(operation) { return Err(Refusal::Operation); }
        Ok(Self { scope: Scope::open(operation), position: 0, requests: 0 })
    }

    pub fn accept(&mut self, raw: &str) -> Result<ArchivePlanTurn<'_>, Refusal> {
        let (operation, packet) = packet(raw, true)?;
        if operation != self.scope.operation { return Err(Refusal::Operation); }
        match packet {
            Packet::Root(ordinal, root) => {
                self.scope.record(ordinal, root)?;
                Ok(ArchivePlanTurn::Root)
            }
            Packet::Complete(count) if count == self.scope.ordered_roots.len() => {
                if self.scope.complete { Ok(ArchivePlanTurn::Verified) }
                else { Ok(ArchivePlanTurn::Verify(&self.scope.ordered_roots)) }
            }
            _ => Err(Refusal::Roots),
        }
    }

    pub(super) fn verified(&mut self) -> &[Root] {
        self.scope.complete = true;
        self.scope.frontier = self.scope.ordered_roots.first().map(|&root| Frontier { root, digest: root.digest, index: 0 });
        &self.scope.ordered_roots
    }

    pub fn observed(&self) -> bool { self.scope.complete || !self.scope.ordered_roots.is_empty() }

    pub fn complete_roots(&self) -> Option<&[Root]> {
        (self.scope.complete && self.position == self.scope.ordered_roots.len()).then_some(&self.scope.ordered_roots)
    }

    pub fn begin(&mut self, digest: Digest) -> Result<PageRead, Refusal> {
        if !self.scope.complete { return Err(Refusal::Unready); }
        if self.scope.pending.is_some() { return Err(Refusal::Busy); }
        let forward = self.scope.frontier.filter(|next| next.digest == digest);
        let page = forward.or_else(|| self.scope.prior.filter(|prior| prior.digest == digest)).ok_or(Refusal::Page)?;
        self.requests = self.requests.checked_add(1).ok_or(Refusal::Busy)?;
        let read = PageRead { operation: self.scope.operation, request: self.requests, advancing: forward.is_some(), page };
        self.scope.pending = Some(read);
        Ok(read)
    }

    pub fn finish(&mut self, read: PageRead, receipt: Option<PageReceipt>) -> Result<(), Refusal> {
        if self.scope.pending != Some(read) || receipt.as_ref().is_some_and(|receipt| receipt.read != read) {
            return Err(Refusal::Stale);
        }
        self.scope.pending = None;
        let Some(receipt) = receipt.filter(|_| read.advancing) else { return Ok(()) };
        let index = read.page.index + 1;
        self.scope.prior = Some(read.page);
        self.scope.frontier = if index == read.page.root.pages {
            self.position += 1;
            self.scope.ordered_roots.get(self.position).map(|&root| Frontier { root, digest: root.digest, index: 0 })
        } else {
            Some(Frontier { root: read.page.root, digest: receipt.next, index })
        };
        Ok(())
    }
}

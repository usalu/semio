//! 🚚️ Exact text resources delivered through window-scoped page requests.

pub const WINDOW_RESOURCE_PAGE_BYTES: usize = 128 * 1024;
/// ✅️ Key prefix for the last packed text leaf of a complete scene page.
pub const WINDOW_RESOURCE_SCENE_PAGE_SEAL_PREFIX: &str = "framework.resource.complete.";
pub const WINDOW_RESOURCE_MAX_BYTES: usize = 4 * 1024 * 1024;
pub const WINDOW_RESOURCE_SCENE_SUPPORT_KEY: &str = "framework.resource.scene.v1";
pub const WINDOW_RESOURCE_REQUEST_ACTION_ID: &str = "setWindowResourcePage";
pub const WINDOW_RESOURCE_REQUEST_OWNER_ARG: &str = "ownerKey";
/// 🧊️ Body key of a surface's content carrier and the last segment of the owner path its content is requested under.
pub const WINDOW_RESOURCE_CONTENT_BODY_KEY: &str = "framework.scene.content";
/// 📦️ Payload bytes one publication of content aims for.
pub const WINDOW_RESOURCE_CONTENT_BATCH_BYTES: usize = 768 * 1024;
/// 🔢️ Contents one batch of requests names at most.
pub const WINDOW_RESOURCE_CONTENT_BATCH_RESOURCES: usize = 96;
/// 🤝️ The `offset` of a scene support marker whose host also receives content.
pub const WINDOW_RESOURCE_CONTENT_SUPPORT_OFFSET: u32 = 1;
const PREFIX: &str = "framework.resource.v1.";
const ATTEMPT_SEPARATOR: &str = ".g";
const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;

fn positive_decimal(text: &str) -> Option<u32> {
    (!text.starts_with('0') && text.bytes().all(|byte| byte.is_ascii_digit())).then(|| text.parse().ok()).flatten()
}

fn hash_from(mut hash: u64, source: &[u8]) -> u64 {
    for byte in source {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

/// 🔑️ Names one text by its content, `<digest>.<bytes>`. FNV-1a/64 is not collision resistant: compare such a key only within one surface instance of one session and never store or share it.
pub fn window_content_key(source: &str) -> String {
    format!("{:016x}.{}", hash_from(OFFSET, source.as_bytes()), source.len())
}

/// 🪪️ Identifies the owner and full content for each page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowResource {
    pub owner: u64,
    pub digest: u64,
    pub bytes: u32,
}

impl WindowResource {
    pub fn matches_owner(self, window: &str, key: &str) -> bool {
        self.owner == Self::owner_digest(window, key)
    }

    /// 🪪️ Derives the stable identity of a semantic resource path within one window.
    pub fn owner_digest(window: &str, key: &str) -> u64 {
        hash_from(hash_from(hash_from(OFFSET, window.as_bytes()), &[0]), key.as_bytes())
    }

    /// 🏷️ Binds a source to one window and one semantic resource path within it.
    pub fn new(window: &str, key: &str, source: &str) -> Option<Self> {
        if source.is_empty() || source.len() > WINDOW_RESOURCE_MAX_BYTES {
            return None;
        }
        let owner = Self::owner_digest(window, key);
        Some(Self { owner, digest: hash_from(OFFSET, source.as_bytes()), bytes: source.len() as u32 })
    }

    pub fn pages(self) -> u32 {
        (self.bytes as usize).div_ceil(WINDOW_RESOURCE_PAGE_BYTES) as u32
    }

    pub fn request_key(self) -> String {
        format!("{PREFIX}{:016x}.{:016x}.{}", self.owner, self.digest, self.bytes)
    }

    /// 📬️ Parses a resource address before the requested page is chosen.
    pub fn parse_request_key(key: &str) -> Option<Self> {
        let mut fields = key.strip_prefix(PREFIX)?.split('.');
        let hex = |text: &str| (text.len() == 16 && text.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))).then(|| u64::from_str_radix(text, 16).ok()).flatten();
        let resource = Self { owner: hex(fields.next()?)?, digest: hex(fields.next()?)?, bytes: positive_decimal(fields.next()?)? };
        (fields.next().is_none() && resource.bytes as usize <= WINDOW_RESOURCE_MAX_BYTES).then_some(resource)
    }
}

/// 📨️ Addresses one attempt of an exact owned resource without changing its content identity.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowResourceAttempt {
    pub resource: WindowResource,
    pub generation: u32,
}

impl WindowResourceAttempt {
    pub fn request_key(self) -> String {
        let base = self.resource.request_key();
        if self.generation == 0 { base } else { format!("{base}{ATTEMPT_SEPARATOR}{}", self.generation) }
    }

    pub fn parse_request_key(key: &str) -> Option<Self> {
        let (base, generation) = match key.rsplit_once(ATTEMPT_SEPARATOR) {
            Some((base, generation)) => (base, positive_decimal(generation)?),
            None => (key, 0),
        };
        Some(Self { resource: WindowResource::parse_request_key(base)?, generation })
    }

    pub fn page_key(self, index: u32) -> String {
        format!("{}.{index}", self.request_key())
    }

    pub fn parse_page_key(key: &str) -> Option<(Self, WindowResourcePage)> {
        let (request, index) = key.rsplit_once('.')?;
        let attempt = Self::parse_request_key(request)?;
        let index = positive_decimal(index)?;
        let page = WindowResourcePage { resource: attempt.resource, index };
        (index <= attempt.resource.pages()).then_some((attempt, page))
    }
}

/// 📄️ Identifies one one-based page of an owned resource.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct WindowResourcePage {
    pub resource: WindowResource,
    pub index: u32,
}

impl WindowResourcePage {
    pub fn key(self) -> String {
        WindowResourceAttempt { resource: self.resource, generation: 0 }.page_key(self.index)
    }

    pub fn parse(key: &str) -> Option<Self> {
        let (attempt, page) = WindowResourceAttempt::parse_page_key(key)?;
        (attempt.generation == 0).then_some(page)
    }

    /// ✂️ Selects an exact bounded page without splitting a UTF-8 scalar.
    pub fn text_range(self, source_len: usize, is_char_boundary: impl Fn(usize) -> bool) -> Option<std::ops::Range<usize>> {
        if self.index == 0 || self.index > self.resource.pages() || source_len != self.resource.bytes as usize {
            return None;
        }
        let boundary = |index: usize| {
            let end = index.min(source_len);
            (end.saturating_sub(3)..=end).rev().find(|&at| is_char_boundary(at))
        };
        let start = boundary((self.index - 1) as usize * WINDOW_RESOURCE_PAGE_BYTES)?;
        let end = boundary((self.index as usize).saturating_mul(WINDOW_RESOURCE_PAGE_BYTES))?;
        (start < end).then_some(start..end)
    }

    /// 🧵️ Borrows the selected page of a contiguous UTF-8 source.
    pub fn text(self, source: &str) -> Option<&str> {
        source.get(self.text_range(source.len(), |at| source.is_char_boundary(at))?)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WindowResourceRefusal {
    Authority,
    Sequence,
    Extent,
    Digest,
    Capacity,
}

/// 📥️ Retains only the contiguous pages of one exact resource until completion.
pub struct WindowResourceReader {
    witness: WindowResourceWitness,
    source: String,
}

impl WindowResourceReader {
    pub fn new(resource: WindowResource) -> Self {
        Self { witness: WindowResourceWitness::new(resource), source: String::new() }
    }

    pub fn resource(&self) -> WindowResource {
        self.witness.resource
    }

    pub fn next(&self) -> Option<u32> {
        self.witness.next()
    }

    pub fn completed_bytes(&self) -> usize {
        self.source.len()
    }

    pub fn accept(&mut self, page: WindowResourcePage, text: &str) -> Result<(), WindowResourceRefusal> {
        let mut witness = self.witness;
        witness.accept(page, text)?;
        self.source.try_reserve(text.len()).map_err(|_| WindowResourceRefusal::Capacity)?;
        self.source.push_str(text);
        self.witness = witness;
        Ok(())
    }

    pub fn complete(&self) -> Option<&str> {
        self.next().is_none().then_some(self.source.as_str())
    }
}

/// 🧮️ Verifies ordered resource pages without owning their allocated storage.
#[derive(Clone, Copy, Eq, PartialEq)]
pub struct WindowResourceWitness {
    resource: WindowResource,
    next: u32,
    hash: u64,
    bytes: usize,
}

impl WindowResourceWitness {
    pub fn new(resource: WindowResource) -> Self {
        Self { resource, next: 1, hash: OFFSET, bytes: 0 }
    }

    pub fn next(&self) -> Option<u32> {
        (self.next <= self.resource.pages()).then_some(self.next)
    }

    pub fn accept(&mut self, page: WindowResourcePage, text: &str) -> Result<(), WindowResourceRefusal> {
        let mut pending = self.begin(page)?;
        pending.append(text)?;
        pending.finish(self)
    }

    pub fn begin(&self, page: WindowResourcePage) -> Result<WindowResourcePageWitness, WindowResourceRefusal> {
        use WindowResourceRefusal::*;
        if page.resource != self.resource { return Err(Authority); }
        if self.next() != Some(page.index) { return Err(Sequence); }
        if self.resource.bytes as usize > WINDOW_RESOURCE_MAX_BYTES { return Err(Extent); }
        let expected = (page.index as usize * WINDOW_RESOURCE_PAGE_BYTES).min(self.resource.bytes as usize);
        Ok(WindowResourcePageWitness { initial: *self, hash: self.hash, end: self.bytes, expected })
    }
}

/// 🧾️ Folds bounded UTF-8 chunks into a page that can commit once at its original position.
pub struct WindowResourcePageWitness {
    initial: WindowResourceWitness,
    hash: u64,
    end: usize,
    expected: usize,
}

impl WindowResourcePageWitness {
    pub fn append(&mut self, text: &str) -> Result<(), WindowResourceRefusal> {
        let end = self.end.checked_add(text.len()).ok_or(WindowResourceRefusal::Extent)?;
        if end > self.expected { return Err(WindowResourceRefusal::Extent); }
        self.hash = hash_from(self.hash, text.as_bytes());
        self.end = end;
        Ok(())
    }

    pub fn finish(self, witness: &mut WindowResourceWitness) -> Result<(), WindowResourceRefusal> {
        use WindowResourceRefusal::*;
        if witness.resource != self.initial.resource { return Err(Authority); }
        if *witness != self.initial { return Err(Sequence); }
        let terminal = witness.next == witness.resource.pages();
        if self.end == witness.bytes || self.end < self.expected.saturating_sub(if terminal { 0 } else { 3 }) { return Err(Extent); }
        if terminal && self.hash != witness.resource.digest { return Err(Digest); }
        witness.bytes = self.end;
        witness.hash = self.hash;
        witness.next += 1;
        Ok(())
    }
}

#[path = "🧊️content-store/🦀️.rs"]
mod content_store;
pub use content_store::{ContentEntry, ContentPicture, SceneContentStore};

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

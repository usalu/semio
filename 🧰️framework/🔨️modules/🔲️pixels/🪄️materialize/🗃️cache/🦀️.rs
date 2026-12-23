//! 🗃️ A first-in, first-out blob cache of a fixed byte size in front of the host; new blobs go on to the host.
use crate::schema::BlobHost;
use semio_framework_pixels_tiles::{TileBlobs, TileHash, MAXIMUM_BLOB_BYTES};
use std::collections::{BTreeMap, VecDeque};

pub(crate) struct Cache {
    capacity: usize,
    bytes: usize,
    peak: usize,
    blobs: BTreeMap<TileHash, Vec<u8>>,
    order: VecDeque<TileHash>,
    written: Vec<TileHash>,
}

impl Cache {
    pub fn new(capacity: usize) -> Self {
        Self { capacity, bytes: 0, peak: 0, blobs: BTreeMap::new(), order: VecDeque::new(), written: Vec::new() }
    }

    pub fn peak(&self) -> usize {
        self.peak
    }

    fn insert(&mut self, hash: TileHash, bytes: Vec<u8>) {
        while self.bytes + bytes.len() > self.capacity {
            let Some(oldest) = self.order.pop_front() else { break };
            self.bytes -= self.blobs.remove(&oldest).map_or(0, |bytes| bytes.len());
        }
        self.bytes += bytes.len();
        self.peak = self.peak.max(self.bytes);
        self.order.push_back(hash);
        self.blobs.insert(hash, bytes);
    }

    /// 📤️ Brings a blob in from the host; `false` while the host does not have it.
    pub fn fetch(&mut self, host: &mut dyn BlobHost, hash: TileHash) -> bool {
        let Some(bytes) = host.load(&hash).filter(|bytes| bytes.len() <= MAXIMUM_BLOB_BYTES && semio_framework_hash::hash(bytes).as_bytes() == &hash) else { return false };
        if !self.blobs.contains_key(&hash) {
            self.insert(hash, bytes);
        }
        true
    }

    /// 📥️ Hands the blobs made since the last flush to the host and lets them leave the cache first, so the tiles a kernel
    /// reads again stay.
    pub fn flush(&mut self, host: &mut dyn BlobHost) {
        for hash in self.written.drain(..) {
            if let Some(bytes) = self.blobs.get(&hash) {
                host.store(hash, bytes.clone());
            }
            if self.order.back() == Some(&hash) {
                self.order.rotate_right(1);
            }
        }
    }
}

impl TileBlobs for Cache {
    fn verified_on_entry(&self) -> bool {
        true
    }

    fn get(&self, hash: &TileHash) -> Option<&[u8]> {
        self.blobs.get(hash).map(Vec::as_slice)
    }

    fn put(&mut self, hash: TileHash, bytes: Vec<u8>) {
        if !self.blobs.contains_key(&hash) {
            self.insert(hash, bytes);
            self.written.push(hash);
        }
    }
}

//! 🗃️ The recent-hash rings of a replica engine: per path the head last seen and the contents it replaced, remembered across restarts in the replica state memo (schema `RecentHashRingPolicy`).
//! @see ../../🎣️tiers/🧬️schema/🔣️.json

use semio_framework_replica_tiers::{ring_depth, ring_paths, ring_push, ring_save_seconds, ring_saved, RING_MEMO};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};

/// 🗃️ The recent-hash ring of one path: the head last seen and the contents it replaced, oldest first (schema `RecentHashRingPolicy`), with a touch counter that orders the paths for the bound and for the persist.
#[derive(Clone, Debug, Default)]
pub struct RingState { pub head: Option<String>, pub ring: Vec<String>, pub touched: u64 }

/// 🗃️ The rings of every path with the touch counter that orders them and when the memo was last written (`true` says it needs a write).
#[derive(Debug, Default)]
pub struct Rings { map: HashMap<String, RingState>, tick: u64, saved_ms: Option<(u64, bool)> }

impl Rings {
    /// 🗃️ Reads the ring back from the replica state memo, the newest `ringDepth` contents of each path (twin of `loadRing`).
    pub fn load(&mut self, memo: Option<&Vec<u8>>) {
        if let Some(Ok(value)) = memo.map(|bytes| serde_json::from_slice::<Value>(bytes)) {
            if value["version"] == 1 {
                for row in value["paths"].as_array().into_iter().flatten() {
                    let (Some(path), Some(ring)) = (row[0].as_str(), row[2].as_array()) else { continue };
                    let ring: Vec<String> = ring.iter().filter_map(|item| item.as_str().map(str::to_owned)).collect();
                    let skip = ring.len().saturating_sub(ring_depth());
                    self.tick += 1;
                    self.map.insert(path.to_owned(), RingState { head: row[1].as_str().map(str::to_owned), ring: ring[skip..].to_vec(), touched: self.tick });
                }
            }
        }
    }

/// 🗃️ The recent-hash ring of one path (twin of `ringOf`): a head that moved since the last look pushes the content it replaced.
pub fn of(&mut self, path: &str, head: &str) -> &mut RingState {
    self.tick += 1;
    let tick = self.tick;
    let state = self.map.entry(path.to_owned()).or_default();
    let mut changed = false;
    if let Some(known) = state.head.clone() { if known != head { state.ring = ring_push(&state.ring, &known, ring_depth()); changed = true; } }
    if state.head.as_deref() != Some(head) { state.head = Some(head.to_owned()); changed = true; }
    state.touched = tick;
    if changed { let at = self.saved_ms.map_or(0, |(at, _)| at); self.saved_ms = Some((at, true)); }
    self.map.get_mut(path).expect("ring state")
}

    /// 🗃️ The ring of a path, if one was seen.
    pub fn get(&self, path: &str) -> Option<&RingState> { self.map.get(path) }

    /// 🕰️ Whether `sha256` is an older content of `path` that the ring remembers and not its head.
    pub fn remembers(&self, path: &str, sha256: &str) -> bool {
        self.map.get(path).is_some_and(|state| state.head.as_deref() != Some(sha256) && state.ring.iter().any(|item| item == sha256))
    }

/// 🗃️ Writes the ring into the replica state memo, at most every `saveSeconds`: the newest `saved` paths (twin of `keepRing`).
pub fn keep(&mut self, memos: &mut BTreeMap<String, Vec<u8>>, now: u64) {
    let Some((at, true)) = self.saved_ms else { return };
    if now.saturating_sub(at) < ring_save_seconds() * 1000 { return; }
    if self.map.len() > ring_paths() + 1000 {
        let mut order: Vec<(u64, String)> = self.map.iter().map(|(path, state)| (state.touched, path.clone())).collect();
        order.sort();
        for (_, path) in order.into_iter().take(self.map.len() - ring_paths()) { self.map.remove(&path); }
    }
    let mut rows: Vec<(&u64, &String, &RingState)> = self.map.iter().map(|(path, state)| (&state.touched, path, state)).collect();
    rows.sort_by_key(|row| *row.0);
    let skip = rows.len().saturating_sub(ring_saved());
    let paths: Vec<Value> = rows[skip..].iter().map(|(_, path, state)| json!([path, state.head, state.ring])).collect();
    memos.insert(RING_MEMO.to_owned(), json!({"version": 1, "paths": paths}).to_string().into_bytes());
    self.saved_ms = Some((now, false));
}
}

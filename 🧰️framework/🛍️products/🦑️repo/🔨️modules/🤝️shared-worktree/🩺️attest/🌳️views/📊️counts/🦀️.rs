//! 📊️ Checks worker view digests and reuses authenticated differences of unchanged physical views.

use crate::physical_observations;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

type Lines = HashMap<String,usize>;

/// 🌳️ One canonical view identity from the replica's attestation.
pub struct View { pub origin: String, pub digest: String }

/// 📏️ The distinct changed paths and those whose differences appear on only one side.
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all="camelCase",deny_unknown_fields)]
pub struct Difference { files: usize, only_here: usize, only_there: usize }

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    own: String,
    peer: String,
    difference: Option<Difference>,
}

fn receipt(slot: &Path) -> Option<Receipt> {
    let facts = slot.symlink_metadata().ok()?;
    if !facts.is_file() || facts.len() > 1024 { return None; }
    let mut bytes = Vec::new();
    File::open(slot).ok()?.take(1025).read_to_end(&mut bytes).ok()?;
    if bytes.len() > 1024 { return None; }
    serde_json::from_slice(&bytes).ok()
}

fn save(slot: &Path, record: Receipt) -> io::Result<()> {
    let temporary = slot.with_extension(format!("{}.tmp",std::process::id()));
    let mut file = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
    let result = (|| {
        serde_json::to_writer(&mut file, &record)?;
        file.flush()?;
        drop(file);
        fs::rename(&temporary,slot)
    })();
    if result.is_err() { let _ = fs::remove_file(temporary); }
    result
}

struct Input { path: PathBuf, digest: String, maximum: u64 }

impl Input {
    fn stamp(&self) -> io::Result<Option<String>> {
        physical_observations::stamp(&self.path, self.maximum).map(|key| key.map(|key| format!("{key}:{}",self.digest)))
    }

    fn read(&self) -> io::Result<Option<String>> {
        let regular = match self.path.symlink_metadata() {
            Ok(facts) => facts.is_file(),
            Err(error) if error.kind() == io::ErrorKind::NotFound => false,
            Err(error) => return Err(error),
        };
        if !regular { return Ok(None); }
        let mut bytes = Vec::new();
        match File::open(&self.path).and_then(|file| file.take(self.maximum+1).read_to_end(&mut bytes)) {
            Ok(_) => {},
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(None),
            Err(error) => return Err(error),
        }
        if bytes.len() as u64 > self.maximum { return Err(io::Error::other("published view exceeds byte bound")); }
        let text = String::from_utf8_lossy(&bytes);
        Ok((semio_framework_hash::sha256_hex(text.as_bytes()) == self.digest).then(|| text.into_owned()))
    }
}

/// 📝️ The accepted reference and its reusable proof, with its lines loaded only on demand.
pub struct ReferenceView {
    input: Input,
    known: Option<String>,
    lines: OnceLock<io::Result<Option<Lines>>>,
}

impl ReferenceView {
    fn lines(&self) -> io::Result<Option<&Lines>> {
        self.lines.get_or_init(|| self.input.read().map(|text| text.map(|text| {
            let mut rows = Lines::new();
            if !text.is_empty() { for line in text.split('\n') { *rows.entry(line.into()).or_default() += 1; } }
            rows
        }))).as_ref().map(Option::as_ref).map_err(|error| io::Error::new(error.kind(),error.to_string()))
    }

    /// 📍️ Accepts the reference using its current revision and prior verified digest, or reads it afresh.
    pub fn read(base: &Path, view: View, maximum: u64, cache: Option<&Path>) -> io::Result<Option<Self>> {
        let input = Input { path:base.join(view.origin).join("view.txt"), digest:view.digest, maximum };
        let slot=cache.map(|cache|cache.join("0.data"));
        let stamp = if slot.is_some() {input.stamp()?} else {None};
        let mut found = Self { input, known:stamp, lines:OnceLock::new() };
        if let Some((_,key,record)) = slot.as_ref().zip(found.known.as_ref()).and_then(|(slot,key)| receipt(slot).map(|record|(slot,key,record))) {
            if record.own == *key && record.peer.is_empty() && record.difference.is_none() { return Ok(Some(found)); }
        }
        if found.lines()?.is_none() { return Ok(None); }
        if let Some((slot,key)) = slot.as_ref().zip(found.known.as_ref()) {
            if found.input.stamp()?.as_ref() == Some(key) {
                let _ = save(slot,Receipt { own:key.clone(), peer:String::new(), difference:None });
            } else { found.known = None; }
        }
        Ok(Some(found))
    }

    /// 🔍️ Uses a prior comparison only after both source revisions and attestation digests agree.
    pub fn compare(&self, base: &Path, view: &View, slot: Option<&Path>) -> io::Result<(Option<Difference>,bool)> {
        let peer = Input { path:base.join(&view.origin).join("view.txt"), digest:view.digest.clone(), maximum:self.input.maximum };
        let peer_key = if slot.is_some() && self.known.is_some() { peer.stamp()? } else { None };
        let witness = slot.zip(self.known.as_ref()).zip(peer_key.as_ref());
        if let Some(((slot,own),key)) = witness {
            if let Some(record) = receipt(slot).filter(|record| record.own == *own && record.peer == *key && record.difference.is_some()) {
                return Ok((record.difference,true));
            }
        }
        let Some(there) = peer.read()? else { return Ok((None,false)); };
        let stats = if peer.digest == self.input.digest { Difference { files:0, only_here:0, only_there:0 } }
            else { let Some(here)=self.lines()? else { return Ok((None,false)); }; difference(here,&there) };
        if let Some(((slot,own),key)) = witness {
            if peer.stamp()?.as_ref() == Some(key) && self.input.stamp()?.as_ref() == Some(own) {
                let _ = save(slot,Receipt { own:own.clone(), peer:key.clone(), difference:Some(stats.clone()) });
            }
        }
        Ok((Some(stats),false))
    }
}

fn difference(here: &Lines, there: &str) -> Difference {
    let mut peers = HashMap::<&str,usize>::new();
    if !there.is_empty() { for line in there.split('\n') { *peers.entry(line).or_default() += 1; } }
    let path = |line: &str| line.encode_utf16().skip(3).collect::<Vec<_>>();
    let own: HashSet<_> = here.iter().filter(|(line,count)| **count > peers.get(line.as_str()).copied().unwrap_or_default()).map(|(line,_)| path(line)).collect();
    let other: HashSet<_> = peers.iter().filter(|(line,count)| **count > here.get(**line).copied().unwrap_or_default()).map(|(line,_)| path(line)).collect();
    Difference { files:own.union(&other).count(), only_here:own.difference(&other).count(), only_there:other.difference(&own).count() }
}

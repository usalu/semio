//! 🌲 Diagnostic RSS observations of an admitted compiler peer's exact descendant tree.

use serde::Serialize;

#[derive(Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Debug, Serialize)]
#[serde(rename_all = "kebab-case")]
pub(super) enum Pressure {
    #[default]
    Unavailable,
    NormalObserved,
    PressureObserved,
}

#[derive(PartialEq, Eq, Debug, Serialize)]
#[serde(rename_all = "lowercase")]
enum Coverage { Unavailable, Partial, Observed }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Observation {
    peak_rss_bytes: Option<u64>,
    samples: u64,
    missed: u64,
    coverage: Coverage,
    pressure: Pressure,
}

#[derive(Default)]
pub(super) struct Measurement {
    peak: Option<u64>,
    samples: u64,
    missed: u64,
    gap: bool,
    last: Option<u64>,
    pressure: Pressure,
}

impl Measurement {
    pub(super) fn observe(&mut self, at: u64, pressure: impl FnOnce() -> Pressure, supported: bool, sample: impl FnOnce() -> Option<u64>) {
        let rule = &super::NATIVE["definitions"]["UnitTreePolicy"]["const"];
        let cadence = super::broker_rule("heartbeatMilliseconds");
        let prior = self.last.unwrap_or(0);
        if self.last.is_some() && at.saturating_sub(prior) < cadence { return; }
        self.last = Some(at);
        self.pressure = self.pressure.max(pressure());
        if !supported { return; }

        self.gap |= at.saturating_sub(prior) > rule["maximumGapMilliseconds"].as_u64().unwrap();
        if self.samples.saturating_add(self.missed) >= rule["maximumSamples"].as_u64().unwrap() {
            self.gap = true;
            return;
        }
        if let Some(bytes) = sample() {
            self.samples += 1;
            self.peak = Some(self.peak.map_or(bytes, |peak| peak.max(bytes)));
        } else {
            self.missed += 1;
        }
    }

    pub(super) fn finish(self, at: u64) -> Observation {
        let gap = self.last.is_some_and(|last| at.saturating_sub(last) >
            super::NATIVE["definitions"]["UnitTreePolicy"]["const"]["maximumGapMilliseconds"].as_u64().unwrap());
        Observation {
            peak_rss_bytes: self.peak,
            samples: self.samples,
            missed: self.missed,
            coverage: if self.samples == 0 { Coverage::Unavailable }
                else if self.missed != 0 || self.gap || gap { Coverage::Partial }
                else { Coverage::Observed },
            pressure: self.pressure,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Record<'a> {
    version: u8,
    key: &'a str,
    at_ms: u64,
    tree: &'a Observation,
}

/// 🗂️ Publishes separate, bounded diagnostic slots without writing forecast inputs.
pub(super) fn publish(history: &std::path::Path, key: &str, at_ms: u64, tree: &Observation) {
    use std::{fs::{self, OpenOptions}, hash::{DefaultHasher, Hash, Hasher}, io::Write};
    let rule = &super::NATIVE["definitions"]["UnitTreePolicy"]["const"];
    let _ = (|| -> Option<()> {
        if key.is_empty() || at_ms == 0 || key.len() > rule["maximumKeyBytes"].as_u64()? as usize { return None; }
        let bytes = serde_json::to_vec(&Record { version: 1, key, at_ms, tree }).ok()?;
        if bytes.len() > rule["maximumRecordBytes"].as_u64()? as usize { return None; }
        let mut hash = DefaultHasher::new();
        (key, at_ms).hash(&mut hash);
        let slot = hash.finish() % rule["slots"].as_u64()?;
        let path = history.with_extension(format!("tree-{slot}.json"));
        let lock_path = history.with_extension(format!("tree-{slot}.lock"));
        let temporary = history.with_extension(format!("tree-{slot}.tmp"));
        let lock = OpenOptions::new().create(true).truncate(false).read(true).write(true).open(lock_path).ok()?;
        lock.try_lock().ok()?;
        let _ = fs::remove_file(&temporary);
        let published = (|| -> std::io::Result<()> {
            let mut file = OpenOptions::new().create_new(true).write(true).open(&temporary)?;
            file.write_all(&bytes)?;
            drop(file);
            fs::rename(&temporary, &path)
        })();
        if published.is_err() { let _ = fs::remove_file(&temporary); }
        published.ok()
    })();
}

#[cfg(test)]
#[path = "🧪️tests/tree_peak.rs"]
mod tests;

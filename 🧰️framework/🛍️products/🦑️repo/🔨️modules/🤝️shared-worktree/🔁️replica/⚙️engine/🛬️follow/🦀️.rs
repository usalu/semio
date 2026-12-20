//! 🛬️ One follow turn of a replica: the journal is read, the queue ranked and the first paths applied through `semio_framework_replica_engine_follow`; the replica offers what an apply needs.
//! @see ../../🛬️engine-follow/🦀️.rs

use super::{Known, Replica, Settings};
use semio_framework_replica_engine_follow::Follower;
use semio_framework_replica_apply::{durable::{Durability, TornLedger}, partial::ApplyState};
use semio_framework_replica_journal::{event::Entry, faults::Faults, lineage::Lineage};
use semio_framework_replica_tiers::EchoRecord;
use std::{collections::{BTreeMap, BTreeSet, HashMap, HashSet}, path::{Path, PathBuf}};

impl Follower for Replica {
    fn settings(&self) -> &Settings { &self.settings }
    fn files(&self) -> &BTreeMap<String, Known> { &self.files }
    fn files_mut(&mut self) -> &mut BTreeMap<String, Known> { &mut self.files }
    fn manifest(&self) -> &HashMap<String, Entry> { &self.manifest }
    fn queue(&self) -> &BTreeSet<String> { &self.queue }
    fn dropped(&self) -> &HashMap<String, String> { &self.dropped }
    fn bases(&self) -> &HashMap<String, String> { &self.bases }
    fn lineage(&self) -> &Lineage { &self.lineage }
    fn receive_only(&self) -> bool { self.receive_only }
    fn event_knows(&self, sha256: &str) -> bool { Replica::event_knows(self, sha256) }
    fn folded_events(&self) -> u64 { self.stats.folded_events }
    fn apply_state(&self) -> &ApplyState { &self.apply_state }
    fn apply_state_mut(&mut self) -> &mut ApplyState { &mut self.apply_state }
    fn durability_mut(&mut self) -> &mut Durability { &mut self.durability }
    fn torn_mut(&mut self) -> &mut TornLedger { &mut self.torn }
    fn faults_mut(&mut self) -> &mut Faults { &mut self.faults }
    fn stuck_mut(&mut self) -> &mut HashMap<String, (String, &'static str)> { &mut self.stuck }
    fn prestaged(&self) -> &HashMap<String, (String, PathBuf, u64)> { &self.prestaged }
    fn prestaged_mut(&mut self) -> &mut HashMap<String, (String, PathBuf, u64)> { &mut self.prestaged }
    fn echoes_mut(&mut self) -> &mut HashMap<String, EchoRecord> { &mut self.echoes }
    fn sets(&self) -> &semio_framework_replica_engine_sets::Sets { &self.sets }
    fn sets_mut(&mut self) -> &mut semio_framework_replica_engine_sets::Sets { &mut self.sets }
    fn echo_held_mut(&mut self) -> &mut HashMap<String, String> { &mut self.echo_held }
    fn echo_restores(&self) -> &HashSet<String> { &self.echo_restores }
    fn echo_restores_mut(&mut self) -> &mut HashSet<String> { &mut self.echo_restores }
    fn kept_edits_mut(&mut self) -> &mut HashMap<String, u64> { &mut self.kept_edits }
    fn kept_marks_mut(&mut self) -> &mut HashMap<String, (u64, Option<String>)> { &mut self.kept_marks }
    fn twin_index(&self) -> &Option<(usize, u64, HashMap<String, String>)> { &self.twin_index }
    fn twin_index_mut(&mut self) -> &mut Option<(usize, u64, HashMap<String, String>)> { &mut self.twin_index }
    fn miss(&mut self, path: &str, hlc: &str, sha256: &str, now: u64) { self.strand.miss(path, hlc, sha256, now); }
    fn want_blob(&mut self, path: &str, sha256: &str) { self.strand.wants.want_blob(path, sha256); }
    fn absorb_loose(&mut self, path: &str) -> bool { Replica::absorb_loose(self, path) }
    fn edited_after_rebaseline(&self, path: &str, target: &Path) -> bool { Replica::edited_after_rebaseline(self, path, target) }
}


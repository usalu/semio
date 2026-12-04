//! 📐️ A wall-time projection of phase profiles from related action processes.

use std::collections::{BTreeMap, BTreeSet};

/// 🪪️ A phase from one emitted process interval.
#[derive(serde::Deserialize)]
pub struct Phase {
    pub id: u32,
    pub depth: u32,
    pub phase: String,
    pub start: f64,
    pub duration: f64,
}

/// 🕰️ Phases anchored to one process's monotonic clock origin.
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Process {
    pub pid: u32,
    pub time_origin: f64,
    pub rows: Vec<Phase>,
}

#[derive(serde::Deserialize)]
struct Report {
    version: u8,
    unit: String,
    #[serde(flatten)]
    process: Process,
}

/// 🧮️ Exclusive wall time by phase and the neutral events observed during the action.
pub struct Observation {
    pub processes: usize,
    pub phases: BTreeMap<String,f64>,
    pub events: Vec<String>,
    pub uncovered: f64,
}

/// 📖️ Reads phase-profile lines embedded in owned child stderr.
pub fn read(stream: &[u8]) -> Vec<Process> {
    stream.split(|byte| *byte==b'\n').filter_map(|line| {
        let report=serde_json::from_slice::<Report>(line).ok()?;
        (report.version==1&&report.unit=="ms"&&report.process.pid>0
            &&report.process.rows.len() as u64<=super::bound("maximumRows")).then_some(report.process)
    }).collect()
}

type Priority = (usize, u32, u32, usize);

/// ⚖️ Allocates each covered instant once. A later process takes precedence over an enclosing process's wait, and nested phases take precedence within a process.
pub fn observe(mut processes: Vec<Process>, wall: f64, mut is_event: impl FnMut(&str) -> bool) -> Observation {
    processes.sort_by(|left,right| left.time_origin.total_cmp(&right.time_origin).then_with(|| left.pid.cmp(&right.pid)));
    let anchor = processes.first().map_or(0.,|process| process.time_origin);
    let mut ids = BTreeSet::new();
    let mut seen = BTreeSet::new();
    let mut records = Vec::new();
    let mut edges = Vec::new();
    let mut events = Vec::new();
    let mut origins = BTreeMap::new();
    for process in processes {
        ids.insert(process.pid);
        let sequence = origins.len();
        let rank = *origins.entry((process.pid,process.time_origin.to_bits())).or_insert(sequence);
        for row in process.rows {
            if !super::phase_valid(&row.phase) || !seen.insert((rank,row.id)) { continue; }
            let event = is_event(&row.phase);
            events.push(row.phase.clone());
            let start = process.time_origin-anchor+row.start;
            let end = (start+row.duration).min(wall);
            let start = start.max(0.);
            if event || end<=start { continue; }
            let priority=(rank,row.depth,row.id,records.len());
            edges.push((start,true,priority));
            edges.push((end,false,priority));
            records.push(row.phase);
        }
    }
    edges.sort_by(|left,right| left.0.total_cmp(&right.0).then(left.1.cmp(&right.1)));
    let mut active = BTreeSet::<Priority>::new();
    let mut charges = vec![0.;records.len()];
    let mut previous=0.;
    let mut covered=0.;
    for (time,begin,priority) in edges {
        if let Some(&(_,_,_,row))=active.last() {
            let duration=time-previous;
            charges[row]+=duration;
            covered+=duration;
        }
        if begin { active.insert(priority); } else { active.remove(&priority); }
        previous=time;
    }
    let mut phases=BTreeMap::new();
    for (phase,duration) in records.into_iter().zip(charges) {
        *phases.entry(phase).or_default()+=duration;
    }
    Observation { processes:ids.len(),phases,events,uncovered:(wall-covered).max(0.) }
}

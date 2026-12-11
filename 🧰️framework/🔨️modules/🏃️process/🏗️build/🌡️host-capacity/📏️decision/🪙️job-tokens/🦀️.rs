//! 🪙️ How many job tokens a running Cargo may use: the jobs its grant booked, grown toward the jobs it asked for while the cores our observed CPU use leaves free allow it, and shrunk back (never under the booked jobs) when they run out. A pure function; the session of `repo cargo` resizes its jobserver with the answer.
//! @see ./🟦️.ts (`hostJobTokensV1`)
//! @see ../../🧪️tests/🪙️job-tokens/🔣️.json
use super::protocol;

/// 🪙️ The token count for one tick: `busy` is the number of cores the host's observed CPU use keeps busy (our own compilers included), `ceiling` the cores the load policy allows (`perCoreCeiling` x cores), `cpu_per_job` the cores one job books. Growth keeps `growSpareJobs` jobs of room free, shrinking starts when the room is that far overdrawn.
pub fn job_tokens(booked: u64, preferred: u64, current: u64, busy: f64, ceiling: f64, cpu_per_job: f64) -> u64 {
    let (booked, preferred) = (booked.max(1), preferred.max(booked.max(1)));
    let current = current.clamp(booked, preferred);
    let spare = protocol()["growSpareJobs"].as_f64().unwrap_or(1.);
    let room = ((ceiling - busy) / cpu_per_job.max(1.)).floor();
    let target = if room - spare > 0. { current as f64 + room - spare } else if room < -spare { current as f64 + room + spare } else { current as f64 };
    (target.max(booked as f64) as u64).min(preferred)
}

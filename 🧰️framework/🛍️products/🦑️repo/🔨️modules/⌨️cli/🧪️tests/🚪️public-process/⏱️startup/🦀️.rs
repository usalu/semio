//! ⏱️ Measures native public process startup against an explicitly selected dispatcher.

use std::{
    env, io,
    path::Path,
    process::{Command, ExitCode, Stdio},
    thread,
    time::{Duration, Instant},
};

struct Sample {
    elapsed_us: u128,
    outcome: &'static str,
}

fn sample(program: &Path, argument: &str, timeout: Duration) -> io::Result<Sample> {
    let mut command = Command::new(program);
    command.arg(argument)
        .env("SEMIO_LANGUAGE", "en")
        .env("SEMIO_REPO_SELF_REINSTALL", "off")
        .env_remove("SEMIO_REPO_PROFILE")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let started = Instant::now();
    let mut child = command.spawn()?;
    let outcome = loop {
        match child.try_wait() {
            Ok(Some(exit)) => break if exit.success() { "ok" } else { "nonzero" },
            Ok(None) if started.elapsed() < timeout => thread::sleep(Duration::from_micros(250)),
            Ok(None) => {
                let _ = child.kill();
                child.wait()?;
                break "timeout";
            }
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(error);
            }
        }
    };
    Ok(Sample { elapsed_us: started.elapsed().as_micros(), outcome })
}

fn quantiles(mut values: Vec<u128>) -> Option<(u128, u128)> {
    if values.is_empty() { return None; }
    values.sort_unstable();
    let nearest_rank = |percent: usize| values[(values.len() * percent).div_ceil(100) - 1];
    Some((nearest_rank(50), nearest_rank(95)))
}

fn report(program: &Path, count: usize, timeout: Duration) -> io::Result<bool> {
    let mut reports = Vec::new();
    let mut passed = true;
    for (name, argument) in [("help", "--help"), ("version", "--version")] {
        let warmup = sample(program, argument, timeout)?;
        let samples = if warmup.outcome == "ok" {
            (0..count).map(|_| sample(program, argument, timeout)).collect::<io::Result<Vec<_>>>()?
        } else {
            Vec::new()
        };
        let success = warmup.outcome == "ok" && samples.iter().all(|sample| sample.outcome == "ok");
        passed &= success;
        let distribution = success.then(|| quantiles(samples.iter().map(|sample| sample.elapsed_us).collect())).flatten();
        let distribution = distribution.map_or_else(|| "null".into(),
            |(p50, p95)| format!(r#"{{"p50Us":{p50},"p95Us":{p95}}}"#));
        let raw: Vec<_> = samples.iter().map(|sample| {
            format!(r#"{{"elapsedUs":{},"outcome":"{}"}}"#, sample.elapsed_us, sample.outcome)
        }).collect();
        reports.push(format!(r#""{name}":{{"warmup":"{}","samples":[{}],"distribution":{distribution}}}"#,
            warmup.outcome, raw.join(",")));
    }
    println!(r#"{{"version":1,"mode":"installed-repeated-spawn","commands":{{{}}}}}"#, reports.join(","));
    Ok(passed)
}

fn main() -> ExitCode {
    let arguments: Vec<_> = env::args_os().skip(1).collect();
    if let [program, count, timeout] = arguments.as_slice() {
        let count = count.to_str().and_then(|value| value.parse::<usize>().ok());
        let timeout = timeout.to_str().and_then(|value| value.parse::<u64>().ok());
        let program = Path::new(program);
        if let (Some(count @ 1..=64), Some(timeout @ 1..=10_000)) = (count, timeout) {
            if program.is_absolute() && (count as u64 + 1) * 2 * timeout <= 120_000 {
                return match report(program, count, Duration::from_millis(timeout)) {
                    Ok(true) => ExitCode::SUCCESS,
                    Ok(false) => ExitCode::FAILURE,
                    Err(error) => {
                        eprintln!("Startup sampling failed: {error}");
                        ExitCode::FAILURE
                    }
                };
            }
        }
    }
    eprintln!("Usage: startup /absolute/path/to/repo sample-count timeout-ms");
    ExitCode::from(2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearest_rank_uses_every_sample() {
        for line in include_str!("quantiles.tsv").lines() {
            let fields: Vec<_> = line.split('\t').collect();
            let [id, samples, p50, p95] = fields.as_slice() else { panic!("Invalid startup fixture: {line}"); };
            let samples = samples.split_terminator(',').map(|value| value.parse::<u128>().unwrap()).collect();
            let expected = p50.parse::<u128>().ok().zip(p95.parse::<u128>().ok());
            assert_eq!(quantiles(samples), expected, "{id}");
        }
    }
}

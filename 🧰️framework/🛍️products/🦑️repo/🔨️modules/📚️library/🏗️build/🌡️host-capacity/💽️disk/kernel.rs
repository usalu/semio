//! ⚖️ Applies the disk wait and volume watermark rules to measured observations.

use std::time::{Duration, Instant};

pub struct Volume {
    pub name: String,
    pub free: u64,
    pub minimum: u64,
}

pub enum Observation {
    Retained,
    Unmeasurable,
    Measured { host: Volume, rust_image: Option<Volume> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome { Clear, Waited, NoController, GaveUp, Cancelled, Retained }

pub enum Progress { Pending, Observing, Cooling, Starting, Running(String) }

pub enum Notice {
    Waiting { volume: Volume, progress: Progress, elapsed: u64, maximum: u64 },
    Done(Volume),
    Timeout(Volume),
}


/// ⏰ The authored wait, poll, and diagnostic intervals in milliseconds.
pub struct WaitRules { pub maximum_ms:u64,pub progress_ms:u64,pub poll_ms:u64 }

/// 🛤️ Advances a wait from its physical observations and bounded controller publication.
pub fn wait(
    rules: WaitRules,
    observe: &mut dyn FnMut() -> Observation,
    publication: &dyn Fn() -> Result<Option<Progress>, ()>,
    cancelled: &dyn Fn() -> bool,
    report: &mut dyn FnMut(Notice),
    elapsed: &dyn Fn() -> u64,
    poll: &mut dyn FnMut(u64),
) -> Outcome {
    let maximum = rules.maximum_ms;
    let mut last_report = None;
    loop {
        if cancelled() { return Outcome::Cancelled; }
        let observation=observe();
        if cancelled(){return Outcome::Cancelled;}
        let (host, image) = match observation {
            Observation::Retained => return Outcome::Retained,
            Observation::Unmeasurable => return if last_report.is_some() { Outcome::Waited } else { Outcome::Clear },
            Observation::Measured { host, rust_image } => (host, rust_image),
        };
        let image_short = image.filter(|volume| volume.free < volume.minimum);
        if host.free >= host.minimum && image_short.is_none() {
            if last_report.is_none() { return Outcome::Clear; }
            report(Notice::Done(host));
            return Outcome::Waited;
        }
        let progress = match publication() {
            Ok(Some(row)) => row,
            Ok(None) => return Outcome::NoController,
            Err(()) => return Outcome::Retained,
        };
        let now = elapsed();
        if now >= maximum {
            report(Notice::Timeout(host));
            return Outcome::GaveUp;
        }
        if last_report.is_none_or(|last| now.saturating_sub(last) >= rules.progress_ms) {
            last_report = Some(now);
            report(Notice::Waiting { volume: image_short.unwrap_or(host), progress, elapsed: now, maximum });
        }
        poll(rules.poll_ms);
    }
}

/// 🕰️ Waits against the system clock with cooperative cancellation during each poll.
pub fn wait_live(
    rules: WaitRules,
    observe: &mut dyn FnMut() -> Observation,
    publication: &dyn Fn() -> Result<Option<Progress>, ()>,
    cancelled: &dyn Fn() -> bool,
    report: &mut dyn FnMut(Notice),
) -> Outcome {
    let start = Instant::now();
    wait(rules, observe, publication, cancelled, report, &|| start.elapsed().as_millis() as u64,
        &mut |milliseconds| {
            let deadline = Instant::now() + Duration::from_millis(milliseconds);
            while !cancelled() {
                let remaining = deadline.saturating_duration_since(Instant::now());
                if remaining.is_zero() { break; }
                std::thread::sleep(remaining.min(Duration::from_millis(25)));
            }
        })
}

/// 📝 Supplies the localized template key and display fields for a disk notice.
pub fn notice_content<'a>(
    notice: &Notice,
    text: &dyn Fn(&str) -> &'a str,
) -> (&'static str, Vec<(&'static str, String)>) {
    match notice {
        Notice::Waiting { volume, progress, elapsed, maximum } => {
            let progress = match progress {
                Progress::Pending => text("progress.pending"),
                Progress::Observing => text("progress.observing"),
                Progress::Cooling => text("progress.cooling"),
                Progress::Starting => text("progress.starting"),
                Progress::Running(value) => value,
            };
            ("waiting", vec![
                ("free", format_bytes(volume.free as f64)),
                ("partition", volume.name.clone()),
                ("mark", format_bytes(volume.minimum as f64)),
                ("progress", progress.to_owned()),
                ("seconds", ((elapsed + 500) / 1000).to_string()),
                ("maximum", ((maximum + 500) / 1000).to_string()),
            ])
        }
        Notice::Done(host) => ("waitDone", vec![
            ("free", format_bytes(host.free as f64)),
            ("partition", host.name.clone()),
        ]),
        Notice::Timeout(host) => ("waitGaveUp", vec![
            ("reason", text("reason.timeout").to_owned()),
            ("free", format_bytes(host.free as f64)),
        ]),
    }
}

/// 📏️ Describes one authored free-space watermark.
pub struct Rule { pub bytes:u64,pub percent:u64 }

fn rule_bytes(rule:Rule,total:u64,alignment:u64)->u64 {
    if total==0{return rule.bytes;}
    let steps=(total as f64*rule.percent as f64/(100.*alignment as f64)).floor() as u64;
    rule.bytes.min(steps.saturating_mul(alignment).max(alignment))
}

/// 🔎️ Resolves the hard watermark with aligned, non-inverted overrides.
pub fn hard_bytes(total:u64,alignment:u64,base:Rule,hard:Rule,soft:Rule)->u64 {
    let candidate=rule_bytes(hard,total,alignment);
    if candidate<rule_bytes(soft,total,alignment){candidate}else{rule_bytes(base,total,alignment)}
}

/// 🧮️ Formats host and image bytes in the original binary units.
pub fn format_bytes(value:f64)->String {
    let mut bytes=value.max(0.);
    let units=["B","KiB","MiB","GiB","TiB"];
    let mut unit=0;
    while bytes>=1024.&&unit<units.len()-1 {bytes/=1024.;unit+=1;}
    let value=if unit==0{bytes.round()}else{(bytes*100.).round()/100.};
    format!("{value} {}",units[unit])
}


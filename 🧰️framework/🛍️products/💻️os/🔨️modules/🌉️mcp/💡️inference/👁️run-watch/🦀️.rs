//! 👁️ Watches one guest inference while it runs: relays its newest intermediate result to the job and stops a
//! run in which nothing moves. See [`super`].

use super::*;
use semio_os_mcp_port::channel_port::InferencePartial;
use semio_os_mcp_wire::job_registry::JobRegistry;

/// ⏱️ How long a run may show nothing, and how often it is looked at.
#[derive(Clone, Copy)]
pub(super) struct InferenceWatchPace {
    pub stall: std::time::Duration,
    pub tick: std::time::Duration,
}

impl Default for InferenceWatchPace {
    fn default() -> Self {
        Self { stall: std::time::Duration::from_millis(INFERENCE_STALL_MILLISECONDS), tick: std::time::Duration::from_millis(INFERENCE_WATCH_TICK_MILLISECONDS) }
    }
}

/// 📶️ Puts one intermediate envelope on its job, marked as partial. An envelope whose value was skipped for its
/// size keeps the previous partial and journals why there is no newer one.
pub(super) fn relay_inference_partial(jobs: &JobRegistry, job_id: &str, partial: &InferencePartial) {
    let Some((header, mut body)) = semio_framework::split_inference_frame(&partial.envelope) else { return };
    let Ok(envelope) = serde_json::from_slice::<serde_json::Value>(header) else { return };
    if envelope["complete"] != false {
        return;
    }
    let progress = jobs.snapshot(job_id).and_then(|snapshot| snapshot.progress).unwrap_or(0.0);
    let echoed = envelope["policy"].as_u64().unwrap_or(0).saturating_add(envelope["previousState"].as_u64().unwrap_or(0));
    let payload = semio_framework::take_inference_segment(&mut body, echoed).and_then(|_| envelope["canonicalPayload"].as_u64()).and_then(|length| semio_framework::take_inference_segment(&mut body, length));
    let Some(payload) = payload else {
        let note = envelope["diagnostics"][0]["code"].as_str().unwrap_or("partial-without-value").to_string();
        jobs.record_event(job_id, &note, envelope["diagnostics"][0]["message"].as_str().map(str::to_string));
        jobs.report_progress(job_id, progress, Some(format!("{note}: intermediate result {} was skipped", partial.sequence)));
        return;
    };
    let origin = guest_job(job_id).map_or(serde_json::Value::Null, |job| serde_json::json!({ "artifactId": job.document_id, "artifactKind": job.service.declared.artifact_kind }));
    let untrusted = run_handler::inference_run_result_value(payload).map(|value| run_handler::untrusted_inference_value(&origin, None, value));
    jobs.set_partial(job_id, serde_json::json!({ "partial": true, "complete": false, "sequence": partial.sequence, "untrusted": untrusted, "payloadBytes": payload.len() }));
    jobs.report_progress(job_id, progress, Some(format!("intermediate result {} is available", partial.sequence)));
}

/// 👀️ Everything that counts as movement: host turns, intermediate results and reported progress.
fn movement(jobs: &JobRegistry, job_id: &str, cancel: &InferenceCancel) -> (u64, u64, Option<u64>, Option<String>) {
    let snapshot = jobs.snapshot(job_id);
    (cancel.turns(), cancel.partial().map_or(0, |partial| partial.sequence), snapshot.as_ref().and_then(|snapshot| snapshot.progress).map(f64::to_bits), snapshot.and_then(|snapshot| snapshot.message))
}

/// 🐕️ Runs `run` on this thread and watches it from another one. Returns its outcome and whether the watch
/// stopped it because nothing moved for `pace.stall`. `renew` is called once per tick while it runs.
#[cfg(not(target_arch = "wasm32"))]
pub(super) fn watch_guest_inference<T>(jobs: &JobRegistry, job_id: &str, cancel: &InferenceCancel, pace: InferenceWatchPace, renew: impl Fn() + Send, run: impl FnOnce() -> T) -> (T, bool) {
    std::thread::scope(|scope| {
        let (finished, watching) = std::sync::mpsc::channel::<()>();
        let watcher = scope.spawn(move || {
            let (mut relayed, mut seen, mut moved_at, mut stalled) = (0, movement(jobs, job_id, cancel), std::time::Instant::now(), false);
            loop {
                let ended = !matches!(watching.recv_timeout(pace.tick), Err(std::sync::mpsc::RecvTimeoutError::Timeout));
                if let Some(partial) = cancel.partial().filter(|partial| partial.sequence != relayed) {
                    relayed = partial.sequence;
                    relay_inference_partial(jobs, job_id, &partial);
                }
                if ended {
                    return stalled;
                }
                renew();
                let now = movement(jobs, job_id, cancel);
                if now != seen {
                    (seen, moved_at) = (now, std::time::Instant::now());
                } else if !stalled && moved_at.elapsed() >= pace.stall {
                    stalled = true;
                    cancel.activation().cancel().cancel_now();
                }
            }
        });
        let outcome = run();
        drop(finished);
        let stalled = watcher.join().unwrap_or(false);
        (outcome, stalled)
    })
}

#[cfg(target_arch = "wasm32")]
pub(super) fn watch_guest_inference<T>(jobs: &JobRegistry, job_id: &str, cancel: &InferenceCancel, _pace: InferenceWatchPace, _renew: impl Fn() + Send, run: impl FnOnce() -> T) -> (T, bool) {
    let outcome = run();
    if let Some(partial) = cancel.partial() {
        relay_inference_partial(jobs, job_id, &partial);
    }
    (outcome, false)
}

/// 🛑️ The typed answer of a run the watch stopped.
pub(super) fn inference_stalled(job_id: &str) -> GatewayError {
    let seconds = INFERENCE_STALL_MILLISECONDS / 1_000;
    GatewayError::new(GatewayErrorCode::BudgetExceeded, format!("inference job {job_id} showed no progress for {seconds} s and was stopped")).with_details(serde_json::json!({
        "jobId": job_id,
        "stallMilliseconds": INFERENCE_STALL_MILLISECONDS,
        "remedy": {
            "en": "Nothing moved: check that the plugin of this inference still answers, then run it again.",
            "de": "Nichts hat sich bewegt: prüfen, ob das Plugin dieser Inferenz noch antwortet, und sie erneut ausführen.",
        },
    }))
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;

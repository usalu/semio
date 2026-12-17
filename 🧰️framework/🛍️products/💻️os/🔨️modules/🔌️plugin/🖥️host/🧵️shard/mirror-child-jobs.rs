/// 🛰️ Mirrors the jobs a child-process shard reported into this process's ledger (called on every receive and after a kill): the newest snapshot replaces the child's rows (owned by its pid), and a dead or killed child ends them all.
pub async fn mirror_child_jobs(transport: &semio_plugin_host_process_transport::ProcessTransport) {
    let Some(owner) = transport.child_id().await.map(|pid| pid as usize) else { return };
    if !transport.is_child_alive().await {
        return semio_plugin_job_ledger::reconcile_remote_jobs(owner, &[], |_, _| {});
    }
    if let Some(live) = transport.take_jobs_snapshot().and_then(|bytes| semio_plugin_job_ledger::decode_live_jobs(&bytes)) {
        let cancel = std::sync::Arc::new(transport.job_cancel_sender());
        semio_plugin_job_ledger::reconcile_remote_jobs(owner, &live, move |actor, job| cancel(actor, job));
    }
}

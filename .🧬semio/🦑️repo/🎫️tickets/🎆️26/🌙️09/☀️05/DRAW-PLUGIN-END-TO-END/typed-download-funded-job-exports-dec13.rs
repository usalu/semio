fn typed_download_origin(
    origin: semio_plugin_abi::wasip2::semio::framework::effects::TypedOperationResultToken,
) -> semio_plugin_reactor_app::TypedDownloadToken {
    semio_plugin_reactor_app::TypedDownloadToken {
        receiver: origin.receiver,
        operation: origin.operation,
        generation: origin.generation,
        sequence: origin.sequence,
        attempt: origin.attempt,
    }
}

fn typed_download_wit_turn<T>(
    budget: JobsWire::JobBudget,
    retirement: bool,
    run: impl FnOnce(&mut StepContext<'_>) -> Result<T, semio_framework_job::OriginalTurnFailure>,
) -> (Wire::RetainedTurnInput, Wire::RetainedProgress, u64, Result<T, Wire::ActorCallFailure>) {
    let wire_input = budget.input;
    let mut spent = RetainedCloneProgress::default();
    let result = job_budget(budget).and_then(|budget| {
        with_entry(|entry| {
            if retirement {
                entry.dispatch_cleanup_value_step(budget.input, budget.step_budget(), &mut spent, original_job_clock, run)
            } else {
                entry.dispatch_value_step(budget.input, budget.step_budget(), &mut spent, original_job_clock, run)
            }
        })
    });
    match result {
        Ok(call) => (wire_input, progress(call.receipt_spent), call.work_units_spent, call.result.map_err(job_failure).map_err(wire_job_failure)),
        Err(error) => (wire_input, progress(spent), 0, Err(Wire::ActorCallFailure::Authority(kind(error.kind)))),
    }
}

pub fn read_typed_download_wit<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    origin: semio_plugin_abi::wasip2::semio::framework::effects::TypedOperationResultToken,
    budget: JobsWire::JobBudget,
) -> JobsWire::TypedDownloadReadCall {
    use semio_plugin_reactor_app::TypedDownloadRead;
    let cancelled = budget.cancelled;
    let (input, spent, work_units_spent, result) = typed_download_wit_turn(budget, false, |cx| {
        if cancelled || cx.is_cancelled() { return Ok(TypedDownloadRead::Pending); }
        semio_plugin_runtime_ops::ops_media::plugin_read_typed_download(runtime, typed_download_origin(origin), cx)
    });
    let outcome = match result.as_ref() {
        Ok(TypedDownloadRead::Complete) => JobsWire::TypedDownloadRead::Complete,
        Ok(TypedDownloadRead::Unknown) => JobsWire::TypedDownloadRead::Unknown,
        _ => JobsWire::TypedDownloadRead::Pending,
    };
    match result {
        Ok(TypedDownloadRead::Chunk(bytes)) => JobsWire::TypedDownloadReadCall {
            input, spent, work_units_spent, outcome: JobsWire::TypedDownloadRead::Chunk(bytes), refusal: None,
        },
        result => JobsWire::TypedDownloadReadCall { input, spent, work_units_spent, outcome, refusal: result.err() },
    }
}

pub fn retire_typed_download_wit<PA: semio_plugin_reactor_app::PluginApp>(
    runtime: &semio_plugin_reactor_lifecycle::life_instance_registry::PluginRuntime<PA>,
    origin: semio_plugin_abi::wasip2::semio::framework::effects::TypedOperationResultToken,
    budget: JobsWire::JobBudget,
) -> JobsWire::TypedDownloadRetireCall {
    use semio_plugin_reactor_app::TypedDownloadRetirement;
    let (input, spent, work_units_spent, result) = typed_download_wit_turn(budget, true, |cx| {
        semio_plugin_runtime_ops::ops_media::plugin_retire_typed_download(runtime, typed_download_origin(origin), cx)
    });
    let outcome = match result.as_ref() {
        Ok(TypedDownloadRetirement::Accepted) => JobsWire::TypedDownloadRetirement::Accepted,
        Ok(TypedDownloadRetirement::Unknown) => JobsWire::TypedDownloadRetirement::Unknown,
        _ => JobsWire::TypedDownloadRetirement::Pending,
    };
    JobsWire::TypedDownloadRetireCall { input, spent, work_units_spent, outcome, refusal: result.err() }
}

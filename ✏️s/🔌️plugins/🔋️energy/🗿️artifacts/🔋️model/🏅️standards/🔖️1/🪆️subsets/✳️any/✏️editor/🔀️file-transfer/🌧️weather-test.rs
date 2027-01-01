//! 🧪️ Funded portable-weather export pages preserve the exact authored UTF-8 bytes.
use super::*;
use semio_plugin::artifact_app_laws::OriginalFixtureCaller;

fn retire_page(page: Vec<u8>, caller: &mut OriginalFixtureCaller) {
    let mut page = Some(page);
    let mut close = RetainedCloneClose::default();
    for _ in 0..100_000 {
        if page.is_none() && close.is_empty() { break; }
        caller.host_turn(|cx| cx.with_original_retirement(|cx| {
            let body = cx.retained_grant().maximum_copy_bytes;
            let quote = close.next_owner_demands::<Vec<u8>>(page.is_some(), &None, body)?;
            semio_framework_job::close_original_effect_step(cx, quote, |effect| {
                if !close.is_empty() { return close.step_granted(body, effect); }
                let turn = close.begin_granted(&mut page, effect);
                semio_framework_value::RetainedWorkPoll::Complete(semio_framework_value::RetainedWorkOutcome {
                    work: turn.work,
                    result: turn.result.map(|step| step.unwrap_or(RetainedCloneStep::Complete(Default::default()))).map_err(Into::into),
                })
            })?;
            Ok(())
        })).unwrap();
    }
    assert!(page.is_none() && close.is_empty());
}

#[test]
fn weather_pages_preserve_bytes_and_stop_on_cancel() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🌧️weather-fixture.json")).unwrap();
    let text = format!("{}{}{}", law["prefix"].as_str().unwrap(), law["repeat"].as_str().unwrap().repeat(law["count"].as_u64().unwrap() as usize), law["suffix"].as_str().unwrap());
    assert_eq!(text.len(), law["length"].as_u64().unwrap() as usize);
    let source = semio_framework_value::paged::PagedUtf8::<8388608>::try_from_str(&text).unwrap();
    let mut caller = OriginalFixtureCaller::admit().unwrap();
    let mut cursor = WeatherPages::default();
    let mut output = None;
    let mut bytes = Vec::new();
    for _ in 0..100_000 {
        caller.host_turn(|cx| cursor.advance(&source, &mut output, cx)).unwrap();
        if let Some(page) = output.take() { assert!(page.len() <= ArtifactOutputChunks::CHUNK_BYTES); bytes.extend_from_slice(&page); retire_page(page, &mut caller); }
        if cursor.complete(&source) { break; }
    }
    assert!(cursor.complete(&source));
    assert_eq!(bytes, text.as_bytes());
    let mut cancelled = WeatherPages::default();
    for _ in 0..100_000 {
        caller.host_turn(|cx| cancelled.advance(&source, &mut output, cx)).unwrap();
        if output.is_some() { break; }
    }
    let page = output.take().expect("first page before cancellation");
    assert!(cancelled.emitted > 0 && cancelled.emitted < source.len());
    retire_page(page, &mut caller);
    let emitted = cancelled.emitted;
    let token = semio_framework_job::root_cancel_token();
    token.cancel_now();
    let mut sequence = 0;
    let mut receipt = RetainedCloneProgress::default();
    let mut context = StepContext::new(
        semio_framework_job::OperationId(1), semio_framework_job::Generation(1),
        semio_framework_job::StepBudget::new(1, u64::MAX, Default::default()),
        token, || Some(0), &mut sequence, &mut receipt,
    );
    assert!(context.is_cancelled());
    assert!(!cancelled.advance(&source, &mut output, &mut context).unwrap());
    assert!(output.is_none());
    assert_eq!(cancelled.emitted, emitted);
    caller.retire_host().unwrap();
}


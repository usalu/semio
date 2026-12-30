import fs from "node:fs";
const edits = {
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/⏱️turn-execution-and-poll-entry/🦀️.rs": [
    [
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult) -> Result<Prepared, semio_framework::Fault>,",
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult, &mut semio_framework_job::StepContext<'_>) -> Result<Prepared, semio_framework_job::OriginalTurnFailure>,"
    ],
    [
      "OpeningPacing::Metered, |_| Ok(())",
      "OpeningPacing::Metered, |_, _| Ok(())"
    ]
  ],
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🌀️poll-kernel-turn/🦀️.rs": [
    [
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult) -> Result<Prepared, semio_framework::Fault>,",
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult, &mut semio_framework_job::StepContext<'_>) -> Result<Prepared, semio_framework_job::OriginalTurnFailure>,"
    ],
    [
      "    let fuel_used=u64::try_from(cx.original_work_units_spent().checked_sub(original_work).ok_or_else(||reactor_close_fault(\"original kernel work observer moved backward\"))?).map_err(|_|reactor_close_fault(\"original turn work exceeds fixed receipt extent\"))?;\n    let reserved_work=cx.reserved_return_work().checked_sub(reserved_work).ok_or_else(||reactor_close_fault(\"reserved kernel work observer moved backward\"))?;\n    let retained_receipt=kernel_work_receipt(budget.retained,original_turn_progress(original_progress,cx.retained_progress())?,fuel_used,original_turn_progress(reserved_progress,cx.reserved_return_progress())?,reserved_work)?;\n    let result = semio_framework::kernel::TurnResult { retained_receipt, ui_patches, effects, presence, next_wake: ARMED_TIMERS.with(|timers| timers.borrow().first()), status, fuel_used, command_ingress, cold_pair_ingress, lifecycle_receipt, ui_patch_receipt };\n    publish_turn_result(runtime, result, focus, retryable_lifecycle, prepare, publish)",
      "    let seal_publication = |result: &mut semio_framework::kernel::TurnResult, cx: &semio_framework_job::StepContext<'_>| {\n        let spent = cx.original_work_units_spent().checked_sub(original_work)\n            .ok_or_else(||reactor_close_fault(\"original kernel work observer moved backward\"))?;\n        let fuel_used = u64::try_from(spent).map_err(|_|reactor_close_fault(\"original turn work exceeds fixed receipt extent\"))?;\n        let reserved_work = cx.reserved_return_work().checked_sub(reserved_work)\n            .ok_or_else(||reactor_close_fault(\"reserved kernel work observer moved backward\"))?;\n        result.retained_receipt = kernel_work_receipt(\n            budget.retained,\n            original_turn_progress(original_progress,cx.retained_progress())?,\n            fuel_used,\n            original_turn_progress(reserved_progress,cx.reserved_return_progress())?,\n            reserved_work,\n        )?;\n        result.fuel_used = fuel_used;\n        Ok(())\n    };\n    let retained_receipt = budget.retained.return_original(Default::default(),0)?;\n    let result = semio_framework::kernel::TurnResult { retained_receipt, ui_patches, effects, presence, next_wake: ARMED_TIMERS.with(|timers| timers.borrow().first()), status, fuel_used: 0, command_ingress, cold_pair_ingress, lifecycle_receipt, ui_patch_receipt };\n    publish_turn_result(runtime, result, focus, retryable_lifecycle, prepare, seal_publication, publish, cx)"
    ]
  ],
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn/🔚️turn-finish/🦀️.rs": [
    [
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult) -> Result<Prepared, semio_framework::Fault>,",
      "    prepare: impl FnOnce(&semio_framework::kernel::TurnResult, &mut semio_framework_job::StepContext<'_>) -> Result<Prepared, semio_framework_job::OriginalTurnFailure>,\n    seal_publication: impl FnOnce(&mut semio_framework::kernel::TurnResult, &semio_framework_job::StepContext<'_>) -> Result<(), semio_framework_job::OriginalTurnFailure>,"
    ],
    [
      "    publish: impl FnOnce(semio_framework::kernel::TurnResult, Prepared) -> T,",
      "    publish: impl FnOnce(semio_framework::kernel::TurnResult, Prepared) -> T,\n    cx: &mut semio_framework_job::StepContext<'_>,"
    ],
    [
      "        let prepared = (|| {",
      "        let prepared: Result<Prepared, semio_framework_job::OriginalTurnFailure> = (|| {"
    ],
    [
      "            let prepared = prepare(&result)?;",
      "            let prepared = prepare(&result, cx)?;\n            seal_publication(&mut result, cx)?;"
    ]
  ],
  "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🧬️wit-bridge/🪢️bridge/🦀️.rs": [
    [
      "|result| kernel_turn_result_to_wit(result, budget), publish_wit_turn",
      "|result, _| Ok(kernel_turn_result_to_wit(result, budget)?), publish_wit_turn"
    ],
    [
      "    debug_assert_eq!(result.effects.len(), prepared.0.effects.len());",
      "    prepared.0.retained_receipt = kernel_retained_receipt_to_wit(result.retained_receipt);\n    prepared.0.fuel_used = result.fuel_used;\n    debug_assert_eq!(result.effects.len(), prepared.0.effects.len());"
    ]
  ]
};
const next = new Map();
for (const [file, replacements] of Object.entries(edits)) {
  let source = fs.readFileSync(file, "utf8");
  for (const [before, after] of replacements) {
    if (source.split(before).length !== 2) throw Error("publication seam anchor absent or ambiguous: " + file);
    source = source.replace(before,after);
  }
  next.set(file,source);
}
if (process.argv.includes("--apply")) for (const [file, source] of next) fs.writeFileSync(file,source);

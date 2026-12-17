# Draw output batching candidate

The guarded [candidate patch](draw-output-batching-dec12.patch) batches only the existing output phase. Each unit still rechecks the actual retained grant, deadline, fuel and cancellation, and retains its own original receipt. It stops on no physical progress, a phase transition, or after one paid action under an explicit semantic single-step ceiling; publication remains a separate command step. A failure includes all prior successfully posted effects in the same Work callback as well as the failed unit's own effects.

The retained-command job invokes Work once per semantic step and records one work_progress increment for the returned Progress. Its upstream worker bounds the callback receipt against the original context grant; the per-turn loan retains the available ceiling rather than limiting the callback to the first quoted item. The loop therefore uses the original fuel and grant, without independently increasing the semantic work count.

The companion test in the patch uses the existing neutral transport fixture and actual Work owner. It compares single-unit and batched turn counts and complete encoded output, checks seven-unit fuel exhaustion and resumption, explicit single-step and a two-item grant, and injects an oversized later source page to check accumulated failure effects. It closes the same Work owners after both paths. This test is prepared but has not been compiled or run.

Registered `repo tools exec git -- apply --check` passed for this patch alone and jointly with draw-output-queue-funding-dec12.patch. No live source was edited. A native companion run and a fresh browser measurement remain necessary; the candidate's effect on latency is not yet measured.

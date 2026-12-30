# Stored file-save failure notice

The save action in the real shell catches file preparation and picker failures, but only calls its localized failure notice when the document is unstored. For a stored document with a visible save failure, a further Save as file failure is logged and gives the user no result. The ordinary Save as file path can also select a last replayable snapshot when the current history exceeds the replay limit; the separate limit notice explicitly labels that snapshot, so this audit does not change that policy.

Mounted bilingual test cases were authored in the existing no-lock-failure suite. Run 20261230T065218725Z-87406-0vxonb did not collect tests: the host memory warden terminated the Vitest worker due to critical swap pressure. No product fix was applied or verified. The ticket-only Vitest config retains the throwing fence for an unrelated missing section module.

## Fix and verification

The later admitted mounted run reproduced both English and German failures (20261230T065411153Z-18875-gnb2br). The save action now reports a localized generic failure for a stored drawing, retaining the existing untitled notice for an unstored drawing. It checks both the captured active program and selected document identity before reporting, so a delayed failure does not appear on a replacement document. The full focused mounted suite passed 7/7 (20261230T065527719Z-18593-dw6pdr), including the unstored and document-switch cases. The ticket-only configuration uses a throwing fence for an unrelated unavailable analytic section; no real browser was launched.

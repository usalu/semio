# Readiness case-capability backoff

The local native stage failed with the canonical directory-partition case-sensitivity refusal. The owned failure evidence included a `[DATA] Fault detail / Fehlerdetail` JSON record with the exact canonical message and an `Internal error` summary with an eight-digit hexadecimal reference. The prior `stage-failed` classification allowed unrelated digest changes to trigger another attempt before the existing backoff elapsed.

The readiness schema now defines a localized `case-capability` reason and includes it in the existing same-stage resource backoff and refresh policy. The stage classifier recognizes only the exact canonical directory schema message in an owned structured fault or exact referenced summary, after interruption and resource-stop classification. A later successful stage clears the failure through the existing success path; the existing retry time remains finite. No storage behavior changed.

A neutral fixture covers both owned forms and malformed, unowned and near-match evidence. Its focused Bun test uses Ajv and a SQLite JSON/string oracle, plus the real readiness decision function to check changed-digest backoff, different-stage isolation, expiration and cleared failure. The bounded run is pending.

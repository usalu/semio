# Retained Remote Operation Schema Comparisons

Read-only parsed comparisons against the current tree. Array values are compared as sets of complete values, so a changed object appears as a missing value; differences do not by themselves establish which version should win.

## .cache/f/lost/1797782219121-464057ae86b0/🔣️.json

Differences: 6

- missing-key /definitions/Policy/properties/unboundNativeOperations: {"description": "Native operations that require an immutable worker execution owner which is not yet available through fleet dispatch.", "items": {"pattern": "^[a-z][a-z0-9-]*$", "type": "string"}, "type": "array", "uniqueItems": true}
- missing-array-value /definitions/Policy/required: "unboundNativeOperations"
- changed-value /definitions/SafeSchedulerRefusal/pattern: {"new": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 (?:excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressure|headroom|memory|generation|physical|absent)(?:: \\d+ of \\d+ MB)?|refused by (?:memory|swap|swap-activity|pressure-critical|pressure-warn|files|load|queue-order|ramp|quiet-limit|occupied|slots|disk|not-ready|draining|warden-cancelled|replica-behind|input-differs)(?:: \\d+ of \\d+ MB)?))?\\)$", "old": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressu…
- changed-value /messages/de/why.no-room: {"new": "kein bereiter Worker hat {need} MB Platz im Scheduler (freier Speicher in seinem Kapazitätsbuch und über der Reserve, je Worker in MB: {rows}); der Scheduler lehnt eine solche Aktion sofort ab", "old": "benötigt {need} MB; verfügbarer Spielraum (MB): {rows}"}
- changed-value /messages/en/why.no-room: {"new": "no ready worker has {need} MB of room in the scheduler (memory free in its capacity ledger and above the reserve, per worker in MB: {rows}); the scheduler declines such an action at once", "old": "needs {need} MB; available headroom (MB): {rows}"}
- missing-key /policy/unboundNativeOperations: ["test-rust"]

## .cache/f/lost/1797780998045-6441a9eb370e/🔣️.json

Differences: 6

- changed-value /definitions/SafeSchedulerRefusal/pattern: {"new": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 (?:excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressure|headroom|memory|generation|physical|absent)(?:: \\d+ of \\d+ MB)?|refused by (?:memory|swap|swap-activity|pressure-critical|pressure-warn|files|load|queue-order|ramp|quiet-limit|occupied|slots|disk|not-ready|draining|warden-cancelled|replica-behind|input-differs)(?:: \\d+ of \\d+ MB)?))?\\)$", "old": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible\\)$"}
- changed-value /messages/de/fault.artifact: {"new": "die Artefakte der Operation konnten nicht zurückgegeben werden: {detail}", "old": "die Build-Artefakte konnten nicht zurückgegeben werden: {detail}"}
- changed-value /messages/de/why.no-room: {"new": "kein bereiter Worker hat {need} MB Platz im Scheduler (freier Speicher in seinem Kapazitätsbuch und über der Reserve, je Worker in MB: {rows}); der Scheduler lehnt eine solche Aktion sofort ab", "old": "die Operation benötigt {need} MB freien Speicher. Gemeldete Kapazitäten in MB ({rows}{more})"}
- changed-value /messages/en/fault.artifact: {"new": "the artifacts of the operation could not be returned: {detail}", "old": "the build artifacts could not be returned: {detail}"}
- changed-value /messages/en/why.no-room: {"new": "no ready worker has {need} MB of room in the scheduler (memory free in its capacity ledger and above the reserve, per worker in MB: {rows}); the scheduler declines such an action at once", "old": "the operation requires {need} MB of available memory. Workers reported these capacities in MB ({rows}{more})"}
- changed-value /policy/limits/maximumArtifactBytes: {"new": 536870912, "old": 1073741824}

## .cache/f/lost/1797774755169-d2aa9c14e81d/🔣️.json

Differences: 4

- missing-key /definitions/Policy/properties/unboundNativeOperations: {"description": "Native operations that require an immutable worker execution owner which is not yet available through fleet dispatch.", "items": {"pattern": "^[a-z][a-z0-9-]*$", "type": "string"}, "type": "array", "uniqueItems": true}
- missing-array-value /definitions/Policy/required: "unboundNativeOperations"
- changed-value /definitions/SafeSchedulerRefusal/pattern: {"new": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 (?:excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressure|headroom|memory|generation|physical|absent)(?:: \\d+ of \\d+ MB)?|refused by (?:memory|swap|swap-activity|pressure-critical|pressure-warn|files|load|queue-order|ramp|quiet-limit|occupied|slots|disk|not-ready|draining|warden-cancelled|replica-behind|input-differs)(?:: \\d+ of \\d+ MB)?))?\\)$", "old": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressu…
- missing-key /policy/unboundNativeOperations: ["test-rust"]

## .cache/f/lost/1797765827681-0114a0a632fb/🔣️.json

Differences: 3

- changed-value /definitions/SafeSchedulerRefusal/pattern: {"new": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible(?:; \\1 (?:excluded by (?:requester|tried|platform|draining|slots|cooling|need|silent|pressure|headroom|memory|generation|physical|absent)(?:: \\d+ of \\d+ MB)?|refused by (?:memory|swap|swap-activity|pressure-critical|pressure-warn|files|load|queue-order|ramp|quiet-limit|occupied|slots|disk|not-ready|draining|warden-cancelled|replica-behind|input-differs)(?:: \\d+ of \\d+ MB)?))?\\)$", "old": "^No compatible worker can accept this action \\(\\d+ workers, \\d+ compatible \\(pinned to ([A-Za-z0-9._-]{1,64})\\), \\d+ with headroom, \\d+ eligible\\)$"}
- changed-value /messages/de/why.no-room: {"new": "kein bereiter Worker hat {need} MB Platz im Scheduler (freier Speicher in seinem Kapazitätsbuch und über der Reserve, je Worker in MB: {rows}); der Scheduler lehnt eine solche Aktion sofort ab", "old": "benötigt {need} MB; verfügbarer Worker-Speicher in MB: {rows}"}
- changed-value /messages/en/why.no-room: {"new": "no ready worker has {need} MB of room in the scheduler (memory free in its capacity ledger and above the reserve, per worker in MB: {rows}); the scheduler declines such an action at once", "old": "requires {need} MB; available worker headroom in MB: {rows}"}

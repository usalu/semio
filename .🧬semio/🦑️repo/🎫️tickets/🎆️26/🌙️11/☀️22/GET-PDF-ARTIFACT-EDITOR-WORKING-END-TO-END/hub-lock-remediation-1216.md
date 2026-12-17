# Hub Cargo lock remediation

Fresh PDF preparation failed at native dependency preflight because `🌎️hub/Cargo.lock` was inconsistent with live workspace manifests and Cargo was invoked with `--locked`. The same refusal was reproduced with managed `repo cargo` metadata, `--offline --locked`, in run `20261216T042812293Z-72027-rmrmz3`.

Managed `repo cargo` metadata with `--offline` refreshed the live hub lock in run `20261216T042850445Z-72834-gks62z`. Cargo reported one added local package, `semio-s-artifact-wfc-grid3d-settings v0.1.0`. The independent managed metadata recheck with `--offline --locked` succeeded in run `20261216T042933364Z-73821-2x00wf`. The lock requirement was not weakened and no compiler or playground was run.

A direct managed `fetch --locked --offline` check was queued for a 2,112 MB Cargo grant; it was cancelled before starting to avoid competing with active work. The next full managed preparation must still verify dependency fetch and the PDF build.

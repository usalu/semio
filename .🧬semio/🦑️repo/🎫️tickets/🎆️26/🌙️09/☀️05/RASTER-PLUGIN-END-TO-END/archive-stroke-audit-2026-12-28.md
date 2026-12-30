# Archive stroke after restore

Run `20261228T024453604Z-92748-cqjblc` published the pre-archive stroke in 314 ms and successfully compared every reopened PNG pixel with the saved image. The subsequent stroke reached the driver asset-change wait and timed out after 60 seconds. The driver also waits in parallel for an `Edit applied` status with a 30-second limit; that wait did not throw first, but the status is not correlated to the new gesture and may be stale. Thus this log does not establish whether the new gesture reached the editor, was refused, or dispatched successfully without a new asset.

The driver selects the restored imported layer, waits for Brush to settle, checks hit testing, and performs a mouse pointer drag. It does not press Space. The ShellHost Space ordering repair applies only when a Space keydown at a pixel editor was held during a transition and therefore does not cover this failure.

The next diagnostic should correlate pointerdown/move/up at the editor with the active layer and readiness, then the paintStroke request and outcome and its published layer image key. The archive test should retain its exact PNG and changed-asset assertions; an uncorrelated status alone is not sufficient. A separate worker is already gathering focused receipt telemetry.

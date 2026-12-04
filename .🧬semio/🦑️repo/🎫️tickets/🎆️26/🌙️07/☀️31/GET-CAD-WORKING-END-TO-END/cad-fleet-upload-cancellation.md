# Fleet unit upload cancellation

During the latest Stdio warden interruption the background Cargo uploader was observed at roughly 1.6 GiB resident. Its PID and command showed an active fleet-upload worker on an earlier sealed implementation. The sample does not establish which upload retained those bytes or how much the timeout bug contributed.

The drainer formerly raced the upload against a timer, recorded a retry and freed its scheduler slot while that upload could still send blobs, publish an action result or renew its claim. The job deadline now becomes a cancellation signal carried through blob lookup and upload, action-result publication and claim renewal. Transport cancellation does not increment the fleet outage breaker. A retry or claim release follows local settlement of the cancelled request. An in-flight renewal is also cancelled and settled before the job returns.

The regression held an actual client blob request open, cancelled it and checked that the transport observed cancellation, no action result was published and fleet health stayed usable. The old code failed that test and the updated code passed it. The running sealed uploader was left in place, so the change does not constitute a live rollout or prove that it reduced that worker’s memory.

The scoped diff passed Git whitespace checks. The combined uploader, CAS-root and build-script transfer suite passed the cancellation regression and six uploader cases before its live Bun process entered the stopped state under host pressure. The wider suite has no terminal verdict yet.

The combined suite later returned 17 passes and one wall-time timeout. The timed-out spool-quota test was the one interrupted while its Bun process was stopped, and a single-test run with a longer allowance passed all 69 assertions in 16 ms. Together the runs cover all 18 tests. The cancellation code remains unverified in a newly launched live background worker.

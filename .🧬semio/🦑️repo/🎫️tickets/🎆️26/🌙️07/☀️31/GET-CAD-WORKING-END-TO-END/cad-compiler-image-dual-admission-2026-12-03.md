# Concurrent CAD compiler-image admission

Stdio Cargo 73547 and paid-root Cargo 21070 are live under compiler brokers 80710 and 78298 respectively. Their separate build lanes are p9a2162 and pf27ae9, but both brokers write the same shared unit cache and headroom ledger under .cache/b/r/m/u. The sampled rows 272806722e8149ed and 1c2300d1a78dea2c were fresh and running. Each requested 15,139,602,432 bytes. The sampled compiler image had 8,361,074,688 bytes available.

The paid retry reported solo admission with 9.8 GiB available for a 14.1 GiB estimate. Stdio had already passed its own admission. The current two rows do not reconstruct the ledger state at the earlier paid decision. Both frozen implementations exclude a process-identity-verified writer after a 20-second heartbeat delay and the producer heartbeat runs on its event loop. This is a reproducible admission risk in the implementation. The retained evidence does not establish that it caused the earlier paid decision. A decayed write reservation cannot remove an otherwise observed running row from the solo decision.

Both Cargo processes are building. No compiler error, actual out-of-space terminal, or safe large reclaim candidate was established in the sample. No ledger row, mounted image, or owner was modified. Current broker processes run their frozen copies, so a change to the live framework sources cannot retroactively repair their admission. The current owners and the real available bytes are being observed.

## Admission correction

A valid running row whose owning process is still considered live now remains visible even if the heartbeat is late. Waiting records still stop holding the queue after the existing freshness threshold and invalid rows keep their existing bounded cleanup. Dead or reused identities are still excluded. The process liveness authority already errs on the side of retaining an existing PID when its birth data cannot be read. The change retains that behavior.

The new filesystem law failed under the old age rule and passed with the correction. Its neutral vectors are checked by Ajv and SQLite. An independent targeted run passed five laws and 58 assertions, covering solo progress, stale waiting rows, independent writers after their reservation ramp, nested admission and aged live running rows. Changes on the live source do not replace either existing frozen broker. At 18:44 CET both compilers remained active and the image had 8,604,864,512 available bytes, up from the preceding sample. No job was restarted or cancelled.

## Host memory suspension after 19:01 CET

The enforcing host warden's current suspension journal names paid broker 78298, Cargo 21070 and its stopped Bun children with their birth identities. The sampled paid Cargo tree had 97 stopped processes, approximately 2.5 GiB of process RSS summed across that tree. The retained test-file grant reported 6,100 MiB observed against 1,659 MiB reserved. Stdio remained live with sampled wrappers sleeping rather than stopped. Neither suite had a verdict, and the sampled image had 6,091,489,280 available bytes. The warden reported a pressure hold and retains authority to resume the paid process tree. No manual signal or new heavy command was sent in response.

## Jobserver evidence

Both running Cargo owners carry a compiler parallelism of one and CARGO_BUILD_JOBS=1, and both broker commands explicitly select parallelism one. Their inherited GNU make flags name separate first-party FIFOs with -j1. A non-consuming byte-count observation found 21 available tokens in the paid pool, whose required initial count is zero. The Stdio pool had zero at that sample. The charged paid test-file grant had a much larger observed footprint than its reservation. The excess token count is an observed admission failure; the identity of the writer and the sequence that produced it are still under investigation.

The live enforcing warden switched which process tree was stopped as pressure changed. Both Cargo owners briefly appeared unstopped and logged additional compile starts at 19:03:56 CET. At 19:05:52 CET the paid tree was stopped again while Stdio remained live. No manual resume, signal, cleanup or FIFO read/write was performed. The current disk and memory warnings do not establish an out-of-space terminal.

## Final Stdio crate memory wait at 19:29 CET

The selected Stdio Cargo owner reached semio_hub_stdio_cad at 669 compile starts. The unit broker observed approximately 6,319 MiB needed against a 1,536 MiB grant, and reported a wait for 4,783 MiB growth after 120 seconds. That sample reported 4,905 MiB host-available and 6,144 MiB reserved. The contemporaneous compiler-image log reported about 7.7 GiB available. The paid owner reached 704 compile starts and its own broker was still processing units and memory growth requests. Neither suite had reported a test result. The selected guard has an actual memory wait for the final Stdio crate; no process was cancelled and no grant was fabricated.

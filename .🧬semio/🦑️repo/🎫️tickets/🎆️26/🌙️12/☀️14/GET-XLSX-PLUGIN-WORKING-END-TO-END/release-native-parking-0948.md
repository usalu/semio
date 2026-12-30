# XLSX release parking and capacity handoff

The active release wrapper sampled at 09:46 UTC was inside the native parking implementation's sleep loop before Bun or another build runtime started. A read-only count at 09:47 found 29 spawned queue files with live process IDs and 12 live parked tickets. The original XLSX request was the twelfth parked ticket, and the shipped native door's spawned-waiter ceiling was eight. The observed queue counts are process-ID censuses, while the actual door also compares process start times.

The original request had no child process. Its exact command and parking ticket were checked, then it received SIGINT and exited 130. The same release target and configuration were submitted through the documented `repo capacity run` route using the original arrival timestamp, 1798360884719, as the requested queue age. This path still requires the repository's real admission grant and runs the same native release target with the existing provenance checks. No capacity floor or work belonging to another job was changed.

The new run is 20261227T094829468Z-58123-tdp2i3, command session 80109. It reported a 512 MB startup request with 28 requests ahead and a memory shortfall under the existing host floor. Component provenance and online Drawing lock reconciliation remain independent. No new Pages output was staged.

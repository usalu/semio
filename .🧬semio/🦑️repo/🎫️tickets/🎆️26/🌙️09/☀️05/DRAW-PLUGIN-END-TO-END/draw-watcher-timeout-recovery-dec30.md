# Draw watcher timeout recovery

The acceptance and promotion watchers previously exited on a single receipt-observation timeout. Two tests reproduced the failure. In watch mode both scripts now wait and re-read their exact receipt after a timeout. A completed failing acceptance still stops promotion. A direct invocation without watch continues to report observation timeouts to its caller.

All three acceptance tests and five promotion tests passed in `20261230T152849634Z-29037-87oky7` and `20261230T152849657Z-29038-f404un`. The current watcher processes were launched before this change and keep the code they loaded. Their existing runs remain authoritative. The patched scripts apply on a later launch if a watcher terminates. No live jobs were restarted for this change.

The combined native regression run is `20261230T152857457Z-29467-nys4ux`. It covers vector media, screen picture ownership, final picture retirement, exact SVG asset reuse, and the raw Arc cold-release regression. Release progress continues under the [replacement receipts](draw-release-resume-checkpoint-dec30.md).

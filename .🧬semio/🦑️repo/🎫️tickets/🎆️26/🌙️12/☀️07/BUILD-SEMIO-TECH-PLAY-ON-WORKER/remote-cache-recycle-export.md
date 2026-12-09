# Remote Cache Recycle Export

The graph-free Nx setup reported a missing `remoteCacheRecycleDueV1` export from the remote-cache memory module. At inspection the live module already exported that function; its modification time was 11:47:14 Pacific on 2026-12-08. The sidecar imports the same named export and supplies the time when hard pressure began and the current time.

The existing focused test imports the function and verifies no handover without sustained hard pressure, no handover one millisecond before the declared duration, and a handover at the threshold. It passed in `20261208T194739664Z-67007-dy9i58` (one test, four assertions). No source edit was needed. This verifies the current live source, not the source view captured by the failed setup.

# Resource Admission Audit

At 06:13 UTC, capacity reported 2.7–3.2 GB available, warn memory pressure, approximately 35.2 GB swap in use, and 2.6–3.5 GB negative admission spare. These observations do not establish stale pressure. Leases reported no deadlock.

The graph-plan grant for pid 50957 had a scoped graph worker pid 16917 running and progressing, with an estimated three minutes remaining. Continue monitoring the existing operation; do not launch another heavy build. Capacity admission is FIFO with aging and safe backfilling, and automatically reclaims dead processes.

Doctor flagged unrelated pid 16536: 2574 MB reserved versus 277 MB observed; its recommendation is to ask its owner whether it is still working. Do not stop it without its owner. Fleet reported zero ready remote workers, so offload was not a reliable immediate option.

The repo tool registry could not admit a lightweight Python invocation due to the same pressure, so this report was written with the native fallback.

# Fleet Census At 17:37 UTC

The managed starter was SEMIO_REPO_SEAL=sealed SEMIO_REPO_SELF_REINSTALL=off repo tools exec --light bun -- -e, invoking read-only repo fleet status --section=workers --json and repo fleet status --json. Run 20261212T173652871Z-52343-bths4t.

At 17:37:00 the worker census reported 0 ready, 1 working, 10 silent, 7 offline and 1 absent, but the worker reader timed out. The scheduler source returned 401, so no eligible ready worker or admission was established. At 17:37:05 the fleet summary reported 1,696,034,816 bytes free against the 14,495,514,624-byte floor; statfs reported 1,696,698,368 bytes. Memory and sealed readers timed out. The g1-m15 marker remains retired for stale-base-write. No heavy job was launched.

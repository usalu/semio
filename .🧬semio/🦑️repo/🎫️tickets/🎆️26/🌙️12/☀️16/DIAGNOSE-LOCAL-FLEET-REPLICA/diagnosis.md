# g1-m07 Replica Diagnosis

- This host is g1-m07. The healer SHA-256 is f05ff6d2cd1c4d20811bd304bd21d0e1e00f7208fe67d44f7b0a919a462d6dcf, matching the prompt.
- Replica bootstrap repeatedly failed with OS error 2. At 18:41 UTC the boot state became running with a native child; no fresh store attestation was observed by 18:43 UTC.
- TCP 127.0.0.1:22977 is open and the roster entry is signed. The last mesh report (16:12 UTC) is stale, though it recorded 13 accepted peers and successful probes to g1-server, g1-m08 and g1-m13. Current peer admission has not been verified. Earlier mesh service logs report a missing image-detach module.
- Replica verify compared 378,810 entries and found 7,170 drift records, including 495 content differences and 97 missing-local entries; output is truncated. State records comprise most of the remainder. The active shared worktree can contain unpublished changes, so an automatic rebaseline would replace files in use; it was not run.
- repo run repo-mcp:install failed because @semio-tech/process cannot be resolved. repo dependencies sync --all failed due to a captured vite version mismatch (7.3.7 versus 1.0.0). repo fleet mesh is unavailable in the installed binary.
- Resume: confirm the new replica attests and mesh report refreshes, recover the dependency generation and reinstall repo, then reconcile the drift without losing concurrent edits before any rebaseline. Verify live peer probes.

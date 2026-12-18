# Repo Install Existing Audit

At 2026-12-18 03:32 UTC the existing repo run repo-mcp:install process chain was 48956 → 49078 → 49112. Repository capacity status identifies 49112 as a 5120 MB command waiting on memory for about 5287 seconds. A separate WFC run, PID 72467, also waits. No duplicate install was started.

The authoritative ~/.local/share/semio/repo/reinstall.log last changed at 01:48 UTC and ends with exit 1, an undefined request.kind internal error. reinstall-last.json reports failure, and current.json selects generation 66d9093464359da5ec3db5523cd496eab2aac3a1ed7e33bb596c615c0defb884. The old failure is not the outcome of the still-waiting process. No newer successful installation or freshness was established; retry the focused tests only after the actual installer succeeds and the selected generation is checked.

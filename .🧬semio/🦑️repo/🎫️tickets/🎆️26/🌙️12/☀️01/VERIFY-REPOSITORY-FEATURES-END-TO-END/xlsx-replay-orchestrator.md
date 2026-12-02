# XLSX Managed Replay Orchestrator

`xlsx-replay.py` prepares the post-publication browser gates for the Strict and Transitional pooled witnesses, sequentially. `--strict-marketplace` adds the corrected tracked marketplace workbook to the Strict host as a separate case. Each case validates input XML with the pinned ECMA schemas, drives open/edit/save/reopen, validates every saved XML part with the matching schemas, and compares logical cells and profile identifiers independently. Case-specific logs are under `🗑️generated`.

The caller must supply `--core-sha256 <fresh-published-sha256>`. The script rejects a missing, malformed or known pre-fix digest and checks the published local core against the pin before activation, browser execution and validation, and again after each gate. The browser checks a fresh response from its requested Office URL against the same digest. The helper resolves Bun through `repo tools exec`, reserves managed capacity for activation, the host and browser, refuses an occupied host port or pre-existing case output, stops its host in a `finally` block and removes temporary host data. Successfully validated downloads are deleted; a downloaded workbook involved in a failure is retained for diagnosis. A short-lived cache symlink points to the ticket-local host data when supported to reduce path length; data is always held in the ticket generated folder.

Dry verification passed on 2026-12-01: Python syntax, ordered Strict/Transitional plan, optional marketplace case, and rejection of missing and pre-fix digests. The repository tool registry was also checked to preserve the relevant replay and host environment variables. No host, browser, schema replay or build was launched by these checks. This is orchestrator preparation only; post-fix acceptance requires the fresh Office publication and an actual successful run. Example after publication:

```text
repo tools exec python3 -- <ticket>/xlsx-replay.py --core-sha256 <fresh-sha256> --strict-marketplace
```

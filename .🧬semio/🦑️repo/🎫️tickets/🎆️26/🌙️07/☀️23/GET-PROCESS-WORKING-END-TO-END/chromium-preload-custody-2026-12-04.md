# Chromium Preload Custody

The V10 gate captured a live ticket fixture before the publication and serial waits, then rejected the run when the live file changed. The snapshot ticket path is a symlink outside the cut and the fixture is absent from the closed snapshot manifest, so it cannot be claimed as source-bound.

The controller now selects the live UTF-8 fixture immediately after the upstream readiness wait. Its immutable in-memory bytes and SHA-256 form an explicit gate fixture identity, independently of the held source digest. The exact bytes travel as base64 with that digest; the Chromium runner validates base64, UTF-8 and SHA-256 before injection and returns its digest in the evidence. The controller rejects an evidence digest mismatch. Later changes to the live fixture no longer invalidate those captured bytes.

Test driven: the new readiness and live-drift regression first failed because the selection function did not exist. After implementation, test-chromium-controller.py passed 10 tests; test-chromium-preload.py passed the shared byte vectors with the independent Node noble SHA-256 oracle and actual runner receipt function, including mismatches and invalid UTF-8. These are browser-free tests; no current acceptance owner was restarted and no Chromium run was launched. Existing running controllers already loaded their own code and do not receive this change.

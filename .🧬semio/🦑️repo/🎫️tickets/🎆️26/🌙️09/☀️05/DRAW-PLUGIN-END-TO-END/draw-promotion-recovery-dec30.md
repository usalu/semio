# Draw Pages promotion recovery

The promotion watcher used to require the original preview at the start of every attempt. If the site publisher committed the exact accepted release and the watcher lost its final inspection, a retry rejected the new installation as an unexpected baseline change. The isolated regression reproduced that failure in 20261230T180743792Z-11537-kov277.

The watcher records the candidate manifest, exact site receipt, destination, preview baseline, and protected file hashes before invoking the publisher. Both its intent and completion receipt are written atomically. A retry of a completed installation compares the accepted manifest and managed files, rechecks protected files against the original plan, and emits the same completion receipt without invoking the publisher again. An unfinished publisher journal still belongs to the transactional site publisher and cannot count as a committed installation. An unrelated installed site or an altered protected file does not create a success receipt.

The promotion contract suite passed seven cases in 20261230T180935025Z-12233-ld0wxy. These use ticket-local fixtures and mock the publisher call. They cover interruption after installation, repeat recovery, drift in a protected file, an unresolved publisher journal, and an installation without an intent. No full checkout publication has run yet.

The run-receipt watcher now falls back to the repo-owned local receipt if its CLI observation times out or returns an error. It checks the format version and exact ID, then applies the existing command and terminal-state proof. Invalid or missing local data leaves the observation pending. The regression failed before the fallback in 20261230T180349552Z-82152-i9atbv and passed with the staging contract suite in 20261230T180411999Z-1907-5iwi32.

The updated promotion observer 20261230T180959712Z-41846-hqd7hc is waiting for the same expanded browser acceptance 20261230T180037551Z-99228-tx5at6. Both production producers and the candidate stage were retained. No production candidate was present when the observer was replaced.

Independent raster probe tests passed three cases in 20261230T180534764Z-85269-2sqgfm. They use authored PNG bytes and prove that the held first decode does not block the second in the test probe. The production Chromium handoff is pending. Fleet test dispatch to the only host then reporting free failed because it had no scheduler registration. The compatible-worker request is 20261230T180640064Z-50323-cntpys and native fallback is 20261230T180140972Z-59108-wajbnh.

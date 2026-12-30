# PDF retained text commit

The native page-editor package check `20261228T054446320Z-71412-vhnnuy` reached 737 compiler starts, including the PDF lift, paint, interaction, panels and page-editor crates. It stopped with two E0425 errors when the PDF view lane referenced an unbound `query` at the ordinary `commit-text-edit` action. No complete native package check or test execution was recorded.

The mounted retained callback now reads the submitted string from `value["text"]`. Missing or non-string text returns without forwarding a mutation. An explicit empty string is still a valid edit. Existing active-object and unchanged-text checks remain in the path, and the forwarded `set-text` uses the resolved PDF page and exact submitted string.

The exact extracted action branch and an independent SQLite predicate passed seven neutral cases at `20261228T083050241Z-59421-k1e77s`, covering Unicode, blank text, missing and numeric payloads, stale editing object, unchanged text and disappearance. The branch fixture supplies stand-ins for action assembly and object lookup. This is not a full package or browser pass. The follow-up native check uses the same managed shared lane and writes `native-page-check-inline.log`; the original failing log is retained.

The follow-up exact run is `20261228T083032729Z-54967-z0y44b` (command session 20092). At 08:31 it had not entered Cargo admission. Rel44 was still in its separate queue before release compilation. The signed fleet snapshot `20261228T083123573Z-62245-lnj2zu` showed only g1-server idle above the scoped memory request. Its checkout readiness remained unavailable in the latest readiness probe.

At 08:59, the native rerun and Rel44 still had zero compiler starts. The scoped peer monitor `20261228T085426534Z-30129-nuhikc` ended after its bounded observation with no enrolled worker above its check margin and submitted no action. The service-only g1-server was deliberately excluded after the current-source readiness twin showed that the worker roster does not include it. No capacity thresholds, credentials or other workloads were changed.

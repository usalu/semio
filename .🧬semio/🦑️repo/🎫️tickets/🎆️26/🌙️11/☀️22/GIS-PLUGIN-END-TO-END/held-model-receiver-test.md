# Held model receiver fixture repair

The receiver gained a binding digest argument before its issued parent. Both receiver contract calls still used the old argument order, so the real parent was passed as the digest and the AsyncResource as the parent. The invented-parent test also failed at the wrong argument. Both now supply the binding digest in the declared position, preserving genuine process issuance and production authority checks.

The runtime digest mismatch test now includes a matching-digest control that reaches past the authority check to the deliberately nonexistent physical runtime. The focused test reproduced 3 pass / 1 fail in run 20261221T014246238Z-3481-9t2lw8 and passed 4 tests / 30 assertions in run 20261221T014316951Z-5926-jgzj3w. The frame cases retain the independent Ajv schema oracle. No production code was changed.

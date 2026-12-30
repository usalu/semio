# Example selection and document load ownership — December 29

The editable Sourcing app routes both stock from catalogue and example selection through host-only archive load effects. The empty example handler constructs an empty document, and Pool reads stock from that document. The other ticket's one report of 282 rows after choosing No example was observed on the separate build n source cut, so reproducing the current browser case still requires a current candidate.

The host load outcome could consume another input's remembered example. An older restock success deleted the newer pick's fallback, and a failed unrelated load restored that fallback as if it owned the pick. The host now checks the actual input sequence before updating that choice's fallback. Refusal restoration also checks the live effect owner. The archive commit order itself was not changed.

Three red cases reproduced the unrelated successful load and the older and unowned failure paths. SQLite verified ownership independently from the language-neutral input rows. The mounted host load and related import suites passed 59 tests and 127 assertions after the repair. Native catalogue replacement and mixed-order mounted browser acceptance remain pending.

## Committed document follow-up

A successful archive commit could be returned to the caller as a failed load if browser persistence or history refresh threw afterward. That also risked restoring the former example while the new document was already installed. The host now settles the exact archive commit before follow-up, clears only the matching example fallback, and preserves the applied result. A failed save reports the save failure and still attempts history refresh. The neutral persistence and history cases reproduced the false refusal before the change. The final five-file host load and import run passed 62 cases and 142 assertions, including the mounted route reaching the archive loader without a picker claim.

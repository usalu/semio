# Tree toggle sweep verification

The Flow source walk could not resolve the shared Tree actions module's sweep owner. The existing caller describes a toggle drag across rows with one dispatch and supplies the pressed state in the button. The owner now marks enabled matching rows during the gesture, orders their distinct keys by first visit, and dispatches once on release. It confines a sweep to one tree and one action scope. A click confined to one row keeps its existing behavior. Pointer cancellation clears the preview without dispatching.

- Missing-module reproduction 20261227T041021593Z-30291-07exc6.
- Four JSDOM cases and 40 assertions passed in 20261227T041112874Z-32076-vcvj0f. They cover deduplication, separate tree and action scopes, disabled rows, wrong pointers, both toggle directions, click preservation, cancellation and preview cleanup.
- An independent SQLite implementation matched the fixture's four result rows in 20261227T041112865Z-32077-kospcf.

The current workspace has no configured sweep producer beyond the optional shared action port. Its data carries an action scope, an identifier and the batch callback. This is a DOM behavior check. Actual Flow release acceptance is pending.

## Reconciled peer contract

Three peers agreed on the authored Tree sweep source at SHA-256 148b4c5ad2e5e106be948259999e9acd6c2f3e904f9e21a858cdddea18189bc0. That source specifies {{ key, member, commit }} and a contiguous range in row order which shrinks when the pointer comes back. Reconciled our added owner to that contract while retaining disabled-row exclusion, tree isolation and preview cleanup (20261227T044302299Z-22083-n2qvnw). The peer contract first failed against the earlier local fixture implementation (20261227T044233234Z-20793-d1rna1), then six real DOM cases passed with 54 assertions (20261227T044316109Z-22814-c3xvqz). SQLite independently matched the six range, release and cancellation outcomes (20261227T044316104Z-22815-sg8fwt).

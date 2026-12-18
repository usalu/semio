# Sealed source namespace

Readiness’s `repo dependencies ensure` failed because the live sealed dependency pointer named snapshot `66ac6e…`, whose header named `/Users/ueli/.l/3f08/s/repo`, while its issued caller named `/Users/ueli/Documents/semio`. The private checkout’s `.🧬semio` is a symlink to the live checkout, so private promotion and live promotion shared pointers and `partition.sqlite`. The issuer correctly refused the mismatched source.

When the existing store path resolves outside its checkout (including nested aliases), its sealed store now lives in a schema-declared, root-hashed namespace under that checkout’s `.cache/f/implementation`, owned by the snapshot lane. Canonical store resolution is shared by entry pointers, partition database and collector. Unaliased live checkout stores retain their existing location. The namespace hashes the actual source directory, without trusting inherited environment markers; it does not itself authorize a caller.

A bounded 8 KiB canonical header read rejects a stored snapshot whose root or entry differs from its store owner. Pointer reads, full verification, group admission and inherited pin read/adoption enforce this. A foreign current pointer no longer makes an old blocked record suppress a fresh legitimate publication. Current valid pins are never modified by this fix. The tested private path has 207 bytes, below the 256-character path constraint.

The schema-backed neutral cases and independent SQLite checks passed in the direct Bun namespace suite (4/4), including live/private group coexistence, wrong-root group and inherited-pin refusal, fresh live recovery despite a stale block, and escaped root handling. The partition retention suite passed 10/10; partition promotion and fallback passed 2/2 and 6/6. The general store suite initially had four unrelated preexisting held-back diagnostic failures; another owner is fixing that helper.

A read-only check later found the live dependency pointer had independently converged at 10:08:33Z to digest `60c06b9d…`, whose header names the live checkout. No active artifact, pin, process or live pointer was modified manually.

After the separate promotion diagnostic repair landed, the broad store suite passed 36/36; partition promotion and fallback passed 2/2 and 6/6. Pin lifetime passed 5/5, and foreground admission passed 6/6. The eight-worker concurrency stress fixture was updated to use a real source header but not run while the CAD graph was active.

## Restoration after shared reassert

Restored source-scoped entry and SQLite store paths, bounded canonical header checks on pointers and snapshot readers, foreign-group pin rejection, collection in the correct namespace, and both pre-lock and locked recovery from a foreign current pointer. The pin-root launch fix carries the held store through to the next door. Live sources were reread after the edits and still contained these changes. Focused namespace suite passed 2/2 (including poisoned pin and original missing-reader error), retained groups 10/10 and trampoline custody 3/3. Broad sealed store suite passed 25/26; its existing policy/schema check found independently that `promotion.storedCollector` is required in schema but missing from the current policy and consumer source after partial replica reassert. The collector owner was notified. No active receipts or store pointers were modified.

The stored-collector policy and its consumer were subsequently reconciled against the neutral idle/background cases: both background cache-GC routes use the published group, and ordinary explicit commands keep their existing behavior. Focused collector test passed 3/3 with SQLite oracle; broad sealed store test then passed 26/26, including the formerly failing closed-schema check.

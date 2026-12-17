# Bounded Semio Remote Cache

The ordinary scheduler treated an exception from remote lookup or archive packing as a task failure. Packing ran before the upload promise's error handler. The HTTP client also buffered complete response bodies before comparing the size, while archive reading published earlier blobs before discovering corruption in a later row.

The local store publishes a successful entry first. Ordinary remote lookup or upload failures now preserve that local path and the task's execution result, with cancellation still reaching task settlement. The HTTP port rejects an oversized declared or observed body, stops reading after timeout or cancellation, and drops irrelevant response bodies. The existing remote byte limit governs each branch. Packing checks the cumulative length while reading. The current packer still receives each individual local blob as a buffer from the local store.

The shared schema closes archive headers and blob rows. Verification rejects duplicate digests, unknown fields, missing or excess bytes, and damaged content before passing any blob to the local store. Actual local and remote hits still check task ownership and declared outputs.

The first focused run `20261216T122302388Z-62682-13nmk9` reproduced six wrong results in lookup, packing and response handling. The archive test then reproduced acceptance of duplicate and open headers and one early local write before a damaged tail `20261216T122513618Z-65620-7z7rqs`. All 24 focused tests and 148 assertions passed `20261216T122845493Z-69830-rojpet`, including actual server round-trip, local restore, transfer limits, timeout, cancellation, and independent Ajv and SQLite checks. These changes are newer than q6.

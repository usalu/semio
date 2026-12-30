# Archive receipt producer

The mounted backbone document-event consumer imported a missing archive receipt function. The archive proof owner now exports the receipt constructor and validates nonempty covered IDs against the shared wire schema. A required proof is unavailable if archive ownership or inspected IDs are absent; schema-invalid IDs are refused, and valid IDs are copied into the receipt.

The disposable inspector now returns `undefined` when authority is unavailable, cancelled, stale, invalid, or fails. This makes its sole caller preserve unavailable rather than interpreting an unproven empty list as a completed local proof. An authentically completed empty result remains distinct. The focused archive-proof suite passed 12 tests and 87 assertions, including an independent Ajv schema oracle. The full browser link was not rerun by this worker.

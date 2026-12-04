# Browser Byte Receipt

The canonical browser component publication now emits a separately owned receipt at `.r/<component-directory>/receipt.json` under the same selected-mode products root. It records the module owner, plugin, package, mode, source-tree digest, compiler provenance digest and optional prepared source-cut digest alongside sorted paths, sizes and SHA-256 digests for every artifact file, including JavaScript, bridge and descriptors.

The assembled roster is hashed before publication. After the atomic module publication, its original reader is held while the complete published roster and bytes are checked against the receipt; only then is the separately owned receipt staged atomically, followed by another reader recheck. Since the two ownership publications are separate, a future resume reader must still verify the current receipt identity and entire current module roster under the appropriate held readers before using it. No build is skipped.

A red test first failed on the absent module. Lightweight Bun tests through `repo tools exec --light` then passed 2 tests and 17 assertions: Python hashlib fixture digests, SQLite order, Ajv schema, byte/roster/identity corruption, and extracted canonical publication behavior including refusal before receipt publication on mismatched bytes. The browser publication module imports successfully. `repo typecheck` waited on unrelated edit health and was cancelled; no full build or typecheck was run.

## Custody and cancellation follow-up

The receipt helper and new publication block were reformatted. Cancellation is checked before and after the roster capture and before even malformed-receipt validation. An isolated test of the actual helper passed 10 assertions for identical bytes with differing owner, profile, source-tree, source-cut or provenance, and pre-aborted capture and verification. Its file-digest dependency was substituted with an independent SHA-256 reader because the live checkout-snapshot import below is broken.

A focused real-custody fixture was added to the existing repository artifact ownership suite. It uses the private repository Original, products reservation, a genuine module destination and shared reader, and a sibling receipt destination beneath the reader's actual phase control, followed by reader recheck. Both `repo test-file --dry-run` and its lightweight Bun route fail before tests at `checkout-snapshot/🟦️.ts:33` because `schema.definitions.ReusePolicy` is absent from the live schema. Thus nested custody is not verified yet. The fixture still requires the declared test envelope and private products/leases preparation. No build-skipping route was changed.

## Real custody verification

After the missing checkout-snapshot schema was supplied by a concurrent owner, the real repository artifact custody fixture passed through `repo tools exec --light bun -- test --config /dev/null` with its named test filter: 1 test, 2 assertions, 20.45 seconds including private products and leases provisioning and retirement. It used the real Original, products reservation, module publication, retained module reader, sibling receipt publication using the reader phase control, and final reader recheck. The focused browser receipt suite also passed 2 tests and 25 assertions, including cancellation and unchanged bytes with altered identity. No chain compile was run.

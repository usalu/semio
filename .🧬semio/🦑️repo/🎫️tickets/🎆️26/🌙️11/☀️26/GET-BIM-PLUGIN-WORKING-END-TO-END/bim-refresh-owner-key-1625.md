# Owner-key candidate rebased on frozen 1625

The isolated overlay `🗑️generated/bim-refresh-owner-key-1625-stage/review.json` has SHA-256 `863a73d10ba26846b8d32d97ce6aa8b98f5528ed465ca05a8f048d2357ba553f`. It is based on frozen 1625 manifest SHA-256 `19eb2dade709cb8efabcca382a08011c74d797f49d932c7574007ca1cc01bef1`, with disabled native-registry composition SHA-256 `582c26839fbf5c9451e5cf99f48529cd7e2377ae344981b6cb9ca82abf8d6544`. Its after object is `6d548a953f1539e98c57a88c097b9e2fc4e824323c05eeab7ab96f281d553060`.

The transformation is applied to the immutable snapshot, not the live manifest. The same hard-false key binding captures the acknowledged owner under funding and checks it against the current cell and before and after each successful refresh step. It does not expose completion custody or issue a witness.

The exact frozen parent contains live_instance_key, NativeCloseKey and its allocation field, the weak cell allocation identity used by the comparison, and conversion from ValueError to OriginalTurnFailure. Tree-sitter parsing and source-bound checks plus SQLite vectors cover the disabled guard and parent pins; they do not prove Rust type checking or actual cleanup. Native compilation remains outstanding.

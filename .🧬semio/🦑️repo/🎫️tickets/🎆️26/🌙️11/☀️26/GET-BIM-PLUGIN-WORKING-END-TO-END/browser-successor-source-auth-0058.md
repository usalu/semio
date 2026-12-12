# Successor source provenance prerequisite

The successor publication probe now acquires the owned checkout hold for the exact workspace, source root and cut and verifies both fixed BCF exporter and IFC writer source files against unique WASI compiler input hashes in the discovered successful compiler receipt, alongside the unique matching component artifact. It emits these producer file digests for a subsequent reviewed identity. The receipt is still selected from actual component lanes named in the managed producer log; callers cannot supply a substitute receipt JSON. The checkout hold in this probe is temporary and released on return.

This remains a publication/source observation, not an authenticated browser handoff: the existing output state `ready` does not prove a live publisher ACK, process ancestry, continuing checkout hold or serving lease. Those separate checks must be met before acceptance. No corrected successor compiler artifact is identified here.

Red run `20261211T005723734Z-2180-psfnqo`; green `20261211T005827600Z-3181-u49ls8` checked matching inputs, wrong cut, source bytes, missing input, component, origin, root and cancellation. Neutral cases are schema checked by Ajv and compared to SQLite. With the actual owned held 5f47 snapshot and preserved compiler receipt, `20261211T005809594Z-2919-k4s09n` verified the historical BCF SHA `a0ed85dd2a8e7f9836dcc1614aedcae356679d17fea3bf6f670302f777277add` and IFC writer SHA `190242fa3826fb430e2e91a253ed7cba037aa7242a125820e6550abbbe448836`. This is a historical negative-control source observation, not evidence of a corrected product or browser pass. No publisher, browser or build was launched.

## SHA-256

- `bim-successor-publication.mjs`: `7add2bc8a1cdb373d470dc1837713ca646060f988c6bc857ce1f865209c5c7f5`
- `bim-successor-publication.test.mjs`: `b70996f3c07c10446a515fa9139a962d0d501daae64b0308fcf5cf33d7d7d185`
- `bim-successor-source.vectors.json`: `98ffdd808ecb3d48b2f6428387eb98e09ac66d18b0a02159672a2c33b419afdb`
- `bim-successor-source.schema.json`: `b7bb99213693fe015aed879994d0ecb8aa7c43a61f95c3879d701956bb732176`

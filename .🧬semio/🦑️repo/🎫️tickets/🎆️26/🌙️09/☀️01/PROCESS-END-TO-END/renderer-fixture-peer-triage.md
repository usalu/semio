# Renderer fixture provenance and recovery

The shared literal import audit found seven test JSON fixtures missing. Authenticated fleet reads `20261228T085445867Z-87715-c2i0s6` and `20261228T085512401Z-89171-63ah0h` found g1-m21 payloads for six, with byte-identical current consumers (including both activation importers). At the coordinator's instruction the following were created exclusively after rechecking current consumer bytes and peer payload SHA-256:

- Action-bus shortcut tooltip `owners.json`: `d90850654b6b5d408a94a50b03a0a388e2e861bf60b61a633314998a4d37a60b`.
- Interpreter surface-focus `activation.json`: `c2baadc111ed916cf08084f2b71425203b8a794c760669c53ae7e099968efffd`.
- Paint2d navigator-camera `held-owner.json`: `427202a7ae16865a5241e2b3bca886a2dd39527ec172e58f6b718c3eb35138cb`.
- Engine command-stall `localized.json`: `148013a6201a9b4510a03c9708f6f575b05ea6e84f431d1d709485d1de59837a`.

Run `20261228T085551438Z-91004-6m01tj` created the first two, then safely stopped at an unrelated candidate selected by an overly broad suffix; that file was not touched. Run `20261228T085611739Z-91760-sfmn8m` created the remaining two using exact basenames. JSON parse and digest checks passed in `20261228T085658699Z-93832-88ppyu`; this is not a behavioral test.

At the coordinator's explicit instruction the remaining three were created exclusively in successful run `20261228T085735205Z-95721-u66732`, after both g1-m01 and g1-m15 payload bytes and live consumer hashes were rechecked:

- ShellHost library attachment `library-attachment.json`: `d883df878d7d9a85d3acbab16d0bbe0191a833846ba9fe664ed52186810fb81e`, eight cases.
- Engine hop trace `🧫️timeline.json`: `6b5f9dfaee540863a0d66ee65d362d911e7a8c182c84a58a52970dfca36dd2ef`, eight switch cases.
- Engine requested utility `lifetime.json`: `de440c1f05bf8f8e4316522defaf7e2da4cb24689228a28ca267b7daed07f625`, seven events.

Other authenticated peers had different fixtures under the same unchanged consumers: library m02 `55db2c1b…` (nine cases), m21 `a5ccf5c6…` (six); lifetime m02 `8d228d5d…` (eleven events), m21 `97bc295a…` (twelve); timeline m18 `327613e4…` (four switches). Peer byte agreement plus identical live consumers were the coordinator's authority for choosing m01/m15, not a claim that timestamps establish the original. Evidence `20261228T085529274Z-89905-p1bfiy` and `20261228T085636804Z-92901-r32qix`. No compiler or full build was run.

Focused existing-test routing was established without graph in `20261228T085757329Z-96911-g0aj97` (one Bun, two React Vitest files). Focused test-file run `20261228T085812873Z-97740-w68r93` passed all three files: document-owner 3 tests, hop-trace 15 and requested-utility 6, for 24 total; snapshot `c3caaf658445`. One unrelated editor-input file changed live during the run, so the verdict applies to that snapshot.

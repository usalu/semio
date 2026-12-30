# Pages staging smoke

## Pack descriptor refusal

The Play verifier previously accepted a component when neither source nor published Pack descriptor existed. The neutral corpus reproduced this in `20261227T133145039Z-36954-3txgim`. The verifier now requires both nonempty files and compares their exact bytes. Noble SHA-256 independently compared matched, changed, absent and empty fixtures. The static-site suite passed 15 tests and 95 assertions in `20261227T133217956Z-38276-m9d6pt`. The staging smoke `20261227T133217939Z-38277-9qprcy` also refused deletion of the source Pack and verified the scratch installed site remained byte for byte identical after refusal. It exercised the install path with a matching pair after restoring the test fixture. No real Pages files were touched.

Source-path scrubbing could change a previously verified JSON descriptor and still publish the candidate. A release fixture reproduced that successful export in `20261227T133614912Z-49378-aywlid`. The exporter now repeats channel and pair verification on the finished immutable trees before exposing its destination. The expanded suite passed 16 tests and 98 assertions in `20261227T133632919Z-49986-pncpe3`, and the actual isolated staging command passed again in `20261227T133632919Z-49985-ls4g32`.

`stage-smoke.ts` builds two synthetic Energy releases using the Play static-site exporter and its neutral distribution fixture. Both component identity and required actions come from the Energy selection; the fixture provides the channel constant. It invokes the actual `stage-release.ts` in a separate Bun process against a destination under the ticket's generated directory.

The smoke passes: a modified candidate tree, a descriptor that differs from its owner's source, and an incompatible interface channel each fail before changing any destination file. A valid candidate stages successfully; Noble SHA-256 snapshots confirm every candidate file and all previous immutable tree files have exact bytes, and CNAME and .nojekyll retain their original bytes. JSDOM independently parses the resulting page and verifies its share-image host. The generated fixture directory is removed by the smoke. This exercises synthetic releases only; it does not validate the native candidate or change the Pages checkout.

Run with `repo tools exec --light bun -- <ticket>/site/stage-smoke.ts`.
## Rollback after publication starts

The scratch release now includes two new immutable trees. A pre-existing destination tree with the candidate's name and different bytes makes the post-install digest check fail. Run `20261228T023607524Z-65734-30lmdb` showed that the old release files were restored while the newly copied bundle was left in the checkout.

Staging now tracks every tree and active file it publishes. A failed stage restores the prior files and moves only its own new trees back into the candidate's scratch directory. A destination that appears before an individual tree rename is refused. If rollback errors occur, the original and recovery errors are reported together and the recovery copies are retained. The whole smoke run passed in `20261228T023644120Z-67836-769d5f`; independent SHA-256 snapshots compare the entire isolated destination before and after the failed stage. The real Pages checkout was outside the test.
The staging command now requires a full browser acceptance receipt. The synthetic smoke builds its fixture receipt from independent Noble digests and verifies rollback or refusal for a missing receipt, a focused-only receipt and a changed but syntactically valid worker. The pre-change run `20261228T024749571Z-99573-i3h7in` failed; the complete smoke passed in `20261228T024829536Z-2378-qjop1a`. The real Pages checkout was outside the fixture and received no changes.

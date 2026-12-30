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

The stage now also requires evidence of the open-tab upgrade for the exact installed and candidate pair. [Neutral upgrade cases](upgrade-acceptance-law.json) cover a missing receipt, a different receipt version or language and changes in either release. The receipt is produced after the browser verifies the predecessor's save while the successor is waiting, exact archive and geometry recovery, and further changes after reopening. The smoke constructs independent Noble digests for a valid pair, refuses all negative cases without changing the scratch destination, then installs the matching pair. The complete staging smoke passed in `20261229T162605678Z-91500-pcqo83`. This is a staging test with synthetic receipts.

## Retained release bytes

The smoke now issues the current version 6 browser receipt. With a matching upgrade receipt and unchanged release files, the real staging command accepted a same-size modification to a predecessor bundle in the candidate. Run `20261230T073354811Z-12882-w7q3es` reproduced the acceptance in the isolated checkout.

Upgrade receipt version 2 requires both origins to have identical served predecessor trees. The open-tab run checks the exact file set and bytes before starting and before writing the receipt. Staging repeats the check before preparing files and immediately before the first rename. The comparison reads regular files in 64 KiB chunks and rejects missing, additional, replaced or nonregular entries. The predecessor manifest supplies the bounded release-tree names.

The neutral fixture `retained-release-law.json` and independent Noble SHA-256 snapshots confirm four changed retained tree shapes and exact rollback or refusal at the actual staging entry point. The valid case installs the replacement and retains all old tree files. The updated smoke passed in `20261230T073514185Z-31460-oc56u1`. The acceptance, payload and origin suites passed 24 tests and 212 assertions in `20261230T073543965Z-39138-dai0vx`. This was an isolated synthetic release. Real browser and Pages staging are still pending.

## Regular Pages files

The payload walker previously counted zero bytes for an indirect path without refusing it. A directory junction aimed outside the candidate reproduced that behavior in `20261230T075257896Z-57330-156nil`.

Browser acceptance, upgrade acceptance and staging now verify that the release tree contains only ordinary directories and regular payload files before reading manifests or running the static checks. The projected combined byte budget is still checked separately. The focused acceptance, origin and payload suites passed 25 tests and 213 assertions in `20261230T075354300Z-71143-3bfi87`. The real staging entry point also refused the linked fixture and installed the regular fixture in the isolated smoke `20261230T075355049Z-69979-rexzsk`. The installed predecessor passed the stricter read-only check at 464,761,609 bytes in `20261230T075405656Z-73662-qpy24j`.

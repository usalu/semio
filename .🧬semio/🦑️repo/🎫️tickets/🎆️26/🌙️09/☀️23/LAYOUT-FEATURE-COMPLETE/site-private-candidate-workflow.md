# Private Site candidate workflow

This is the Playground Site owner at `🧑‍💻dev/🌐️site`. The older distribution command at `🚚️distribution/🌐️static-site/🏃️execution` is separate and requires an existing checkout with matching CNAME and .git. They share lower-level installation primitives.

## Current API

- The live Site CLI registers `publish` and `promote`. The original retained runner calls the historical `publishSiteCandidateV1` or the historical CLI `candidate` from held Site source. The historical writer creates the final candidate directory before writing all files and publishes the exclusive receipt last. Receipt-aware consumers can wait for completion. An ordinary directory reader can still see the partial tree.
- `publishSiteV1` stages a copy of the input, verifies and packs it, renders site pages and fingerprints the result in `writeSite`. It then takes the canonical destination lock and calls `installSite`. The dry-run goes through the same destination plan and path admission, returns a report, and retains no runnable bytes.
- `prepareStaticSiteInstallationV1` creates the canonical `<destination>.publishing/new` under the publishing owner marker. It is an interrupted-installation journal, and recovery can delete its incomplete contents. `installPreparedStaticSiteV1` validates complete destination/new/old path budgets and plain ancestors before writes, backs up owned files and rolls back on abort. Keep both APIs on the final installation side.
- `readSitePromotionCandidateV1` already verifies the pinned receipt, each plain file’s size and digest, `index.html`, and the active asset release’s derived digest. `promoteSiteV1` stages another verified copy, checks HTML references, takes the final destination lock and reuses the ownership and journal checks. It preserves protected and locally edited files and the deployed asset closure. Unlisted files are ignored during promotion. The generic local host is a folder server and must receive only an owner-admitted complete candidate.

## Reproduction against the current path APIs

```sh
repo tools exec --light --language=en bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️23/LAYOUT-FEATURE-COMPLETE/site-private-candidate-paths.mjs'
```

The script performs read-only path admission against the live functions and the installed receipt’s portable paths. It includes a synthetic depth witness that continues to fail journal admission after the installed receipt changes. The 217-file installed inventory gave these UTF-16 lengths in run `20261227T124949288Z-29924-4m1pvf`.

| Destination | Largest final path | Largest journal path | Paths beyond 256 in journal |
| --- | ---: | ---: | ---: |
| Ticket generated folder, c-closure | 250 | 265 | 14 |
| Ticket generated folder, one-letter c | 242 | 257 | 1 |
| Pages checkout | 174 | 189 | 0 |

## Permanent route

1. Factor the live build staging, browser descriptor validation, package-asset admission, pack, page rendering, size limits, link validation and final fingerprints into one callback-scoped publication plan. Keep the staging owner alive through that callback. Have existing publish, a new explicit private prepare command, and their tests share it. A prepare build should hold the exact managed Vite and guest owners or verify their pinned input receipts before copying. Use the live Site implementation and current admitted input receipts together.
2. Materialize the plan into an exclusive, private work directory on the same filesystem as the candidate. Validate the final path and the actual staging, packed and materialization paths using their own names. Use short staging names outside the final tree. A private candidate never needs the final checkout’s backup and journal paths. Bind an immutable release identity by hashing every file actually copied and write the receipt only after all paths pass. Reject symlinks, case-fold and normalization collisions, reserved files and unexpected additions. An owned outer candidate container with an absent final `site` child gives a cross-platform ownership boundary for an atomic directory rename. Serve the resulting child only after the rename and receipt validation. Clean only the reserved scratch owner on failure or cancellation.
3. Return the final path and receipt digest together with build provenance. The proof runner pins that digest, checks guest provenance and each HTTP byte, then executes its browser journeys against the complete directory. Existing `promote --candidate … --receipt-sha256 … --destination …` remains responsible for checkout ownership, retention and rollback. It installs the verified bytes without a second build.

Cover final-fits/journal-fails for private prepare; abort or mutation in the final copy leaving no exposed site; pre-existing destination and alias refusing replacement; intact protected checkout files; and byte-identical promotion after a private browser check. A candidate created through the former direct writer is useful as a regression case for exposure before receipt.

## Existing verification

Run the following focused tests from the workspace. The Site tests passed four cases for the same-target lock, cancellation, foreign installation directory and pinned promotion in `20261227T125026979Z-32515-yz1ngk`. The distribution tests passed ten path-budget and file/symlink-ancestor cases in `20261227T125026983Z-32516-s9qv6a`.

```sh
repo tools exec --light --language=en bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🌐️site/🧪️tests/🟦️.ts' -t 'promotion installs only the pinned current release with exact bytes|publication refuses a foreign directory|cancelling an update restores the previous Pages contents|another publisher holds the same destination lock'
repo tools exec --light --language=en bun -- test './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/🟦️.ts' './🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧪️tests/installation-boundary.test.ts' -t 'installation checks the final|publication refuses a journal path|refuses .* through an ancestor'
```

No live Site source, held build, or Pages checkout files were changed by this audit.

## Live candidate implementation follow-up

The new live CLI candidate route shares the validated Site plan, copies into private staging, writes the receipt exclusively, validates every staged byte against the pinned receipt, and renames the complete directory into the candidate target. The owner separately tightened the packed-stage lifetime, same-device preflight and post-rename cleanup.

The read-only case witness confirmed that macOS resolves `index.html` and `INDEX.HTML` to the same inode and digest even though only one exact name appears in the directory. Invocation `20261227T125525423Z-51495-tovbtj`. The real candidate test demonstrated the vulnerable behavior before the fix: a custom pack inventory declared two byte-identical spellings and the candidate sealed successfully. Invocation `20261227T125706938Z-57174-hcr6o4`.

Publication now checks every path component for aliases after NFC normalization and case folding. It also refuses a file used as a parent directory. Checks cover the raw build inventory before cloning, the packed inventory before reading planned bytes, the full generated output and receipt name, and receipts consumed by the private-candidate reader and promotion. The neutral corpus covers case and NFC aliases at leaf and parent positions, file/directory conflicts, and nonconflicting siblings. The candidate and pinned reader test passed in `20261227T125751299Z-59741-jfmqw8`. The existing independent path witness now uses ICU to check the same neutral cases and passed in `20261227T125751046Z-59740-p4l20u`. Exact lookup spelling of a single unaliased receipt entry remains a separate concern.

The cross-volume read-only witness projected a 256-unit target under `/Volumes/semio-store`. The ordinary sibling work name reached 265 units and climbing produced a 253-unit staging path on a different device. Invocation `20261227T125556676Z-53308-ucfaqb`. This is the boundary addressed by the candidate owner’s same-device preflight. No real candidate or Pages installation was needed for that witness.

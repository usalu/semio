# Hold the verified Pages cohort during export

The standalone command returns the identity of the cohort it verified. The release exporter now accepts that identity with `--cohort` and passes it to the held publication reader. The reader refuses a replacement before copying assets; the byte-copy routine also checks the identity of the cohort it reads. The Pages watcher then independently rechecks the exported manifest before Chromium and installation.

Bun's independent SHA-256 implementation and Ajv verify the neutral fixture covering a matching cohort, a newer cohort and a malformed expected identity. Before the change the last two cases produced an export under `20261226T224038113Z-34257-8v6acw`. All three passed under `20261226T224111574Z-36971-tzv9xv`, with 8 assertions. Both rejection cases left the destination and staging folder absent. The native publication and browser run still require a built cohort.

## Published runtime claims

The site verifier now compares all catalog receipt claims and the plugin ID against the actual component receipt in the published file tree. Before the change it accepted a catalog naming a different plugin under `20261226T224308358Z-46001-njrx43` even with a valid canonical receipt. The neutral fixture exercises plugin ID, profile, Wasm size, source tree digest and provenance digest. Ajv checks the fixture catalog against the canonical schema and Lodash independently checks the exact receipt projection. This verifies consistency within the published cohort. The fresh descriptor run and the standalone build each still have their own source receipt.

## Verify the packed versioned route

The browser gate checks the release identity in `semio-site.json`, requires the corresponding bootstrap on disk, and verifies that Chromium actually fetched that same version's `semio-boot.js`. This applies to staged and installed output. The older watcher cannot pass its raw export to this verification gate. A negative fixture under `20261226T231950378Z-13078-r470xs` refused the unpacked distribution before launching Chromium. The packed English and German fixtures passed under `20261226T231950466Z-13079-f597kg`, and the early boot fault fixture passed under `20261226T231950491Z-13080-3oeotz`.

## Browser verification inside the staged installation

The positive integration fixture passes through the actual versioned site packer and transactional static-site publisher. It checks that the checkout has no published index while Chromium verifies the staged directory, then repeats the same smoke after installation and confirms the existing Git metadata. Both languages passed on both surfaces under `20261226T232319804Z-24751-7hczn0`. The assets and UI in this fixture are synthetic. The native Architect cohort still needs the same gate.

### Managed installer smoke

A repeat of the real pack and transaction fixture passed English and German Chromium before and after installation under `20261226T232732424Z-38148-y1l55g`. It includes the exclusive receipt creation and streaming digest guard. The focused staging suite now covers 53 assertions. See [verified staging](🌐️verified-staging.md).

The new `verify-pages-harness.py --test-managed-install` takes the same fixture through the real repository CLI, using synthetic placeholder Architect inputs for its manifest admission. The first run (`20261226T232819934Z-40634-xcz1j6`) reached publication staging, then refused to start the child verifier because the invocation did not designate the process provider. The checkout install was never reached. A separate `--test-managed-refusal` fixture checks that the actual browser failure reaches the installer caller and compares every checkout file after refusal.

The managed static-site route now uses the framework command runner with the issued environment, deadline and cancellation authority. The second fixture (`20261226T232920040Z-43813-af9m9l`) packed 11 inputs, verified both locales against the 16-file staged site, installed 17 entries and passed both browser locales after install. This is the same command path the release watcher will use on the real distribution.

A deliberate failure in the packed JavaScript initially timed out because the real bootstrap catches import errors and logs them to the console. The verifier now races the readiness wait against either a page exception or a console error. The managed route then forwarded the deliberate fault and kept every checkout file byte-identical under `20261226T233104691Z-49048-eh6ro9`. The English and German success case passed again before and after installation under `20261226T233104817Z-49047-whpegn`.

The static-site pack, boot, installation and publication regression suites passed 74 tests across nine files with 578 assertions under `20261226T233424943Z-60468-1ti8sw`. That run covers the versioned URL layout, rollback, required asset admission, release retention and staged verifier cases.

The four exact-cohort and catalog-receipt tests passed independently with 26 assertions under `20261226T233501920Z-62923-tt6d2a`. Included with the full Play publication tests, 11 passed and the full-grid runtime asset test still failed on its unavailable Remodel component under `20261226T233451256Z-62209-og26uk`. The real standalone Architect target has not reached that verification stage.

The Chromium preflight now includes [durable reload after a CSV update](browser-persistence-gap.md). The English and German versioned fixture passed before and after the managed install, and a fixture that discards edits on reload was refused before any checkout changes.

### Standalone release identity in streamed output

The watcher now requests unprefixed streamed build output and reads both channels through EOF. It requires exactly one distinct verified cohort digest and exit zero. The same receipt may appear on both channels. A thin harness exercised the actual publisher function with chunk splits, an unterminated final line, matching and conflicting duplicates, a failed build and a missing digest. All six cases passed under `20261226T235537703Z-18346-ls7awn`. That receipt tests stream handling; the real standalone build still needs to emit its digest.

### Explicit export destination under the snapshot runner

The release export's single absolute folder argument is forwarded unchanged by `snapshotDoorRequestV1` and preserved by the export script's path resolution. The script reads under the held expected-cohort lease and hashes the copied bytes. The target's declared `dist/cdn` is used for ordinary default exports. For custom exports it is absent from the source snapshot, and `snapshotPublishOutputsV1` skips absent outputs without reading or removing their live counterparts. The code only treats a thrown publication error as failure. The focused snapshot routing and output-publication suites passed 12 assertions under `20261226T235830326Z-28175-glf1yy`, including the absent-output case. These checks cover path and runner behavior; a built Architect cohort is still required to exercise the exact release command.

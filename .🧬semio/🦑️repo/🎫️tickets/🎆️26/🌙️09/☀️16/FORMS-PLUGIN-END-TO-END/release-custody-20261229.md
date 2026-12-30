# Forms release custody audit, 29 December 2026

Read-only inspection of retained local evidence around 12:05 UTC. The Pages checkout and build were not changed.

## Historical preview and installation

- Repo run `20261229T092742043Z-62858-ey0gw6` logged `PREVIEW http://127.0.0.1:61928 release 80f921de1f7e files 1255 at /Users/ueli/Documents/semio/.cache/scratch/p-27z31D/v`. Its eventual exit 130 followed interruption of the serving process; this is not a completed full-build witness.
- Repo run `20261229T094327949Z-94143-vq3y97` ran `forms-journeys-run.ts` against that same origin, finished exit 0, and its output says 98 Chromium tests passed in 14.1 minutes. Its run began during the preview run and finished before that server was interrupted. The retained text log establishes the historical browser result and origin, but is not itself a cryptographic attestation of the served bytes.
- Repo run `20261229T095800565Z-19156-du7umd` finished exit 0. Its output states installed release `80f921de1f7e`, 1,255 files, 98 journeys, and compared 1,257 files identical to the tested copy with README retained. The installer compares CNAME by trimmed host, not exact bytes. The preceding run `20261229T095751226Z-18904-k1ackp` installed then failed on exact CNAME bytes; the subsequent successful run used the host comparison.
- The preview work directory `.cache/scratch/p-27z31D` is absent, so its packed source, served file tree and receipt cannot currently be independently rehashed. The successful installer run's command records the report path only as a truncated `/private/tmp/claude-501/s/037368078642/scr…`; the original JSON report was not identified in this inspection. The installation log is retained, but its results cannot substitute for a fresh byte comparison with the vanished preview.

## Native and full-build evidence

The session note explicitly says `publish-forms.ts` with its build and native receipts was not used. `native-suite-20261229.md` records 507 passed and later 509 passed across 23 binaries, but a scan of all retained 29 December `.cache/f/runs/*/output.log` files found no corresponding raw native harness output; the only matches were quotations of the note. No successful `forms-native.ts` owner invocation was found in the retained run metadata. The required `🗑️generated/forms-native-capture.json` and companion receipt are absent. This is a bounded local search, not proof no copy exists elsewhere. The documented native pass is therefore historical narrative rather than the structured evidence required by today's publisher.

## Reproducible current gate

The full route in `current-forms-release.ts` requires exact successful descriptor, transpiler, editor and Graph owner run IDs; invoke the coordinator with those IDs and `--build-only` through `repo tools exec --light bun -- <ticket>/current-forms-release.ts ...`. It runs the Forms component/descriptor pair and `repo ./📜️script.ts dev browser-build forms release`, then emits `FORMS_FULL_BUILD_V1` over the owner manifest and output files. This is output custody, not an independent source-freshness attestation; a concurrent same-owner write between build completion and witness capture remains a limitation.

Separately run `repo tools exec --light bun -- <ticket>/forms-native.ts` from the workspace root. It runs the locked workspace library tests with structured capture and two specified integration targets under repo cargo. Retain the successful outer run ID, `forms-native-capture.json` and its provenance receipt. For final staging, `current-forms-release.ts --publish-after <full-build-run-id> <native-run-file>` verifies the witness, snapshots and packs those bytes, discovers and runs all Chromium journeys, verifies the native capture and stages the accepted preview. The native run file must contain the exact successful outer run ID. Current source and successful owners must be established afresh; historical preview evidence cannot satisfy this full-build/native gate.

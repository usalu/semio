# CAD Pages qualification handoff

The private production qualifier has no durable all-gates-ready receipt. It verifies the complete native stage and extension inventory before and after the 29 serial gates, pins the entry and manifest hashes, logs each child exit, and returns a failing exit status when any child fails. Those observations live in the run log. Individual browser receipts, native file verification JSON, the static publication receipt, and the previous release readiness notes do not bind those exit results to the installed package in one machine-readable record.

The current official static-site command supports `--verified-preview <receipt>`. The argument is optional. When passed the exact private stage's `.static-site.json`, the publisher independently stages the freshly repacked distribution, then checks host, release, unique listed paths, hashes and byte counts under the publication lock before calling transactional installation. Its distribution-scope check permits separately verified carried release and stable files. The static receipt proves package identity. It has no browser verdict. The [older final installation checklist](cad-pages-final-install-checklist.md) describes the earlier manual dry-run/post-install comparison and predates this input. The [official browser-site route note](cad-official-browser-site-route-dec30.md) also distinguishes isolated build/pack, browser qualification, and installation.

## Smallest durable handoff

Add a CAD ticket-only JSON Schema and shared reader. Keep the product-neutral publisher as the byte-and-checkout guard, and keep the packed receipt valid for non-browser publication workflows.

- Use a closed versioned receipt with `host`, `release`, `coreSha256`, `indexSha256`, `manifestSha256`, `packedReceiptSha256`, a versioned gate-policy identity, and one result for every required gate. Record a managed run identifier when present for diagnostics. The strict conductor should accumulate gate results and write a single bounded receipt only when all required gates pass, final native verification succeeds, and the test server shuts down normally. A named diagnostic run, partial run, or browser failure must leave no success receipt.
- Keep one shared ordered required-gate roster so the writer and promotion reader cannot disagree. Reject duplicate, missing, unknown, and nonzero gate results. Pin the policy revision to the version reviewed for promotion and advance it when an acceptance contract changes. The artifact digest should be taken over the exact private static receipt bytes, along with separate manifest, entry and CAD core checks. Avoid inferring provenance from paths, dates, or log motifs.
- Require explicit qualification and private packed receipt inputs in a ticket-only production promotion entry point. Before invoking the publisher, validate the closed schema, roster and private receipt digest and run the existing independent native verification with extensions required. Pass a private exclusive copy of the exact checked receipt bytes to the official command as mandatory `--verified-preview`. A controlled staging file remains outside the site and checkout and is removed after the official command returns. This preserves the publisher's in-lock comparison even if the unpacked inputs drift after browser qualification.
- Emit the qualification receipt outside the packed site and Pages checkout, into an exclusive per-run destination. Use an owned temporary file and atomic publication so failed or interrupted runs do not leave a success file or replace an earlier receipt. Keep the candidate's existing static manifest and publication receipt contracts unchanged.

The receipt attests the gate contracts, which must themselves fail on a rejected condition. The [browser preflight](cad-native-browser-preflight-dec29.md) identified extension runtime errors as report-only. The gate now rejects them as described below. A passing suite receipt should not be described as proof that any report-only metrics or diagnostics met a threshold.

Use a neutral roster/identity fixture and an independent SQLite set comparison for exact gate coverage. Cover a complete match, swapped candidate or static receipt, missing/duplicate/unknown gate, failed gate, named-only execution, stale policy identity, malformed or oversized receipt, and interrupted write. A disposable fake publication sink can assert that invalid evidence produces zero promotion calls and valid evidence forwards the exact verified byte receipt. The existing generic static-site test already checks publication-scope preview equality and rejects a missing path before installation.

Source evidence `20261230T012523627Z-97821-k04ze4` (current ticket qualifier and installer), `20261230T012534915Z-98324-3khqxk` (prior checklist and current route), `20261230T012538951Z-98696-kmt2tf` (in-lock identity check), and `20261230T012551735Z-99470-6vhimr` (test coverage and gate count). No code changes, build, browser or promotion ran.

## Implemented CAD handoff

The [closed receipt schema](production/cad-qualification.schema.json) is shared by the strict producer and independent Python promotion reader. The strict runner requires a fresh explicit receipt path under the ticket generated folder, and verifies that the declared exact 29-gate order matches its actual catalogue. It writes the receipt after all gates return zero, the independent post-run file verification succeeds, and the test server closes. An exclusive hard-link publication makes the fully written record visible atomically and refuses an existing receipt. Run on a local volume supporting hard links, such as APFS, NTFS or ext4. Named diagnostic runs do not issue a receipt.

Use the same explicit private packed stage and raw distribution that produced it.

```sh
receipt="$ticket/🗑️generated/cad-qualification.json"
repo tools exec -- bun -- "$ticket/production/qualify-candidate.mjs" \
  "$private_packed_stage" "$release" "$core_sha" production --qualification-receipt="$receipt" --native-roster="$native_roster"

repo tools exec --light python -- -I "$ticket/production/promote-qualified-cad.py" \
  "$receipt" "$private_packed_stage" "$raw_distribution" "$pages_checkout" \
  --deployed-release "$deployed" --native-roster="$native_roster" --dry-run
```

Append `--baseline "$baseline"` if the checkout still requires a validated legacy baseline. The same guard without `--dry-run` performs the authorized installation. The existing official distribution-route publisher re-packs and compares the exact checked receipt before installing. The wrapper does not change the generic publisher or release format. Keep the receipt and repo run output with the release evidence.

The test suite started red while the producer/consumer modules were absent (`20261230T012646814Z-3438-da06tr`, `20261230T012741090Z-6843-00wbw5`). Bun passed 16 tests including the existing environment-isolation coverage and the new exclusive receipt witness (`20261230T012846068Z-10741-3hb9a5`). Independent Python/SQLite exercised the same neutral roster law and a fake publisher, including changed bytes, a changed core and mid-verification mutation (`20261230T012847033Z-10785-k4f7zp`). Node parsed the changed runner (`20261230T012847234Z-10733-ct9nd5`). No native build, browser, or real Pages invocation ran.

## Strict extension runtime diagnostics

The historical Pages probe expected 404s when intentionally requesting extensions absent from its older core-only deployment. That was a direct diagnostic and is documented in [workflow coverage](workflow-coverage-audit.md). The production driver expects all extension routes to succeed. Its factory probe instantiates and compares real descriptors without injecting an error. Either required-extension flag now makes observed uncaught page errors and error-level browser console messages fail the runtime gate. It emits the full count and first 20 messages after normal browser cleanup. An early route or factory rejection still prints available runtime errors and preserves the original failure. A direct unflagged probe keeps its report-only diagnostics.

A neutral fixture covers a clean strict run, both kinds of strict error, the historical non-strict 404, and capped output. The new witness failed before implementation `20261230T013042227Z-18589-4yl321`, then passed with the existing evidence suite `20261230T013107282Z-20702-667gmh`. Independent SQLite verified all five policy rows `20261230T013108687Z-20445-dci4q6`. The updated receipt version is 2 so older weaker receipts are refused. The combined Bun suite passed 25 tests `20261230T013126752Z-22328-kqdldo` and Python promotion verification passed `20261230T013127753Z-22322-16zfzy`. No Chrome or native build ran.

## December 30 camera and B-rep coverage

Version 3 introduced the mandatory ordered roster of 30 gates. The `camera-stability` gate follows `camera` and verifies selection, undo, redo and reload on the exact candidate. The existing `brep-artifact` gate also checks all seven canonical B-rep group counts and coedge incidence. The commands above remain applicable. The guarded installer rejects earlier receipt versions. [Camera coverage and receipts](cad-camera-production-gate-dec30.md) · [B-rep coverage and receipts](cad-brep-production-gate-dec30.md)

## Registered release input

The preferred route builds the five browser components, publishes their model evidence, and builds the owned release React site in one invocation. Reuse the held cut from the Core attempt:

```sh
repo dev browser-site cad release --component-source="$source_sha256"
repo dev browser-pack cad "$managed_output" "$private_raw" --raw
```

Verify all five published model receipts against the exact cut and frozen locks as their heads become available. Export each model through its registered reader when the managed Products image is detached. Set `managed_output` to the path printed by the first command. The second keeps the managed Vite reader held through the copy, exports only declared files and writes a sibling JSON receipt. Use a new short physical path inside the workspace for the copied distribution. The current landing receipt already includes release-relative paths as long as 166 UTF-16 code units, so a private stage nested under the long ticket path cannot hold every file within the 256-unit path limit. Keep the receipt and run evidence linked from this ticket.

Prepare a new short private candidate with a `.git` marker and a `CNAME` of `cad.semio-tech.com`. Run the CAD static-site packer on the exact exported raw directory, compute and verify the resulting versioned release and core pins, then follow the strict 30-gate qualification and guarded installation commands above. Keep the raw export and packed stage distinct from the user’s Pages checkout.

The local Vite configuration reads the held catalog and session, normalizes scoped CAD static assets, and uses application-local storage. The production qualifier checks original WASM bytes through the encoded release route. The previous packer remains available if the official route cannot produce the complete and verifiable candidate. [Official local-site integration](cad-official-local-site-integration-dec30.md) · [Raw export](cad-official-raw-vite-export-dec30.md) · [Transport verification](cad-native-core-format-verification-dec30.md)

## December 31 native roster requirement

Version 4 introduced the external `--native-roster` shared by qualification and promotion. [Exact native CAD roster](cad-native-roster-qualification-dec31.md)

## Exact component custody update

The current qualification schema is version 5. It keeps the same ordered 30 Chromium gates and requires independent evidence for every shipped CAD component core. The Box preview gate now measures the compositor while the pointer moves and after Escape. The active import cancellation gate now holds delivery of the second read and checks that trusted Cancel calls abort while the same transfer row is still mounted. [Compositor witness](box-preview-visual-audit-jan1.md) · [Active cancellation witness](production/cad-cancel-active-order.md)

The Actions inventory gate now exercises keyboard activation from Actions and checks that ordinary Search excludes the catalogue action. [Actions keyboard and Search witness](cad-action-keyboard-audit-jan1.md)

Produce the roster from the held browser modules and the five frozen model receipts with `collect-cad-native-roster.ts` before qualifying. Pass the same explicit `--native-roster="$native_roster"` to the strict qualifier and the guarded installer. See the [native roster commands and verification](cad-native-roster-qualification-dec31.md).

## App-channel source admission

Before compiling a newly captured source cut, require the canonical pin, renderer and guest app-channel versions to agree and both sides to declare the same ordered SubmitMediaExport fields. The strict capture checks the live tree before copying and verifies the exact five source claims and parity inside its held snapshot. Run `repo tools exec --light bun -- ./<ticket>/production/preflight-cad-app-channel.mjs <cut> <full-digest>` for an already held cut. Live channel 29/30/29 and unequal fields were reproduced at `20270101T122726758Z-45169-9lz4br`. The current held cut passed at `20270101T122726804Z-45170-icfted` and seven neutral cases passed at `20270101T122726699Z-45171-wym4cr`. [Shared app-channel owner work](../../../🌙️09/☀️05/BLOCK-PLUGIN-END-TO-END/📓️app-channel-window-contract.md)

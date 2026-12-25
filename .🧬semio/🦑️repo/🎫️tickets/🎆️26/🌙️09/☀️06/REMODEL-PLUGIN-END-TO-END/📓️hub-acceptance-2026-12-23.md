# 🤝️ Hub acceptance, 2026-12-23

State: prepared and unit-tested. **Nothing has run against a live Hub yet**; no Hub law, no `space` describe, no `os-hub` build. Waiting for the coordinating session's go.

## Command

`sh T/🐍️hub-acceptance-run.sh` (resume: `SEMIO_ACCEPTANCE_FROM=os-hub|hub`; both languages: `SEMIO_ACCEPTANCE_LOCALES="en de"`; disk: `📓️hub-disk-plan-2026-12-23.md`).
Per language it runs `a-<locale>` (two editors, then B on the viewer surface, then a cold profile) and `v-<locale>` (B is a real Spectator of the space). The first failure ends the run. Report, pictures, `dev-hub.log` and `playground.log` lie in `T/🗑️generated/<name>`.

Steps in order: describe `space`, `os-hub`, catalogue and Hub (`🐍️hold-hub.ts`, keeps the data across restarts), API checks (`🐍️hub-api-probe.ts`), graceful restart, checks, crash, checks, playground session (`🐍️publish-session.ts`), playground, served components equal the published ones (`🐍️served-components.ts`), browser journeys. `SEMIO_ACCEPTANCE_UNTIL=os-hub|api` ends earlier. The builds wait for 5 GB of memory and for disk 3 GB above the floor.

## Build attempts for `space`

| Time | Result |
| --- | --- |
| 16:42 | refused by the memory guard, nothing compiled |
| 16:50-17:50 | 921 units, then compile error: generated design tokens of 21 Dec in `~/.rb/pg`, newer `dag` board crate. Patch `🩹️dag-design-tokens-2026-12-23.patch`, applied 17:52, not yet compiled |
| 19:10-19:42 | no memory, then stopped at the 6 GB disk floor, nothing compiled |

After the patch, 24 crates of `space` that this build needs have never compiled; every name they import exists. `os-hub`'s crates differ from the tree in which it type-checks in 3 crates only.

## Defects found by reading and fixed

| Defect | Fix |
| --- | --- |
| Any export over 30 s closed the page | downloads have their own 180 s limit |
| The shared edit steps ran after the remodel checks, when A has duplicate windows and B a fresh profile, and compare both views for equality: they could not pass | the edit steps run first |
| An already served playground, or one without the `remodel` component, was misread by the script | both cases are handled |
| The run continued after a failure | the runner, the remodel stages and the script stop at the first one |
| The viewer was never checked to be read-only | see below |
| Pictures only on failure | both people after finalize, viewer with the Model window, after cold reopen |

## Read-only viewer

- `a-<locale>`: no import, stream, control point or calibration command, no run or media tab, no enabled undo or redo; the start, finalize, pause, undo and delete keys leave the document export byte-identical for editor and viewer.
- `v-<locale>` (existing shared journey): a Spectator gets no edit control, and a write sent with their own sign-in straight to the Hub must be refused with the Hub's head unchanged. The remodel viewer shows no text, so A's live edit is a ground control point and B's canvas picture must change (`viewerVerbs` in the program matrix pins).

## Read and found consistent

Credential seeding, sign-in, cross-origin rules, space creation, sharing and roles, admin capability, creation catalogue id, payload blobs (format, routes, rights, order), snapshot file name, German texts.

## Open until the live run

- Whether `components describe space --facet browser` stages the module the playground needs.
- Not on the path: atomic media groups are sent without blobs (Hub log limit 496 KiB); share-link sockets receive blob references they may not fetch; `:Nb` references are not in `~/.rb/pg`.

## Tests

`👥️two-human/🧩️opened` 12 of 12, remodel browser suite 22 of 22, program matrix pins 5 of 5, `🧪️head.test.ts` 3 of 3. `tsc` reports no error in the changed files (it does elsewhere).

## Checked without a Hub

- The probe's edit of 4 MB (17 payloads) survives the client and the server frame byte for byte; the first version of the probe would have failed here and is fixed.
- `🐍️hold-hub.ts` launches and stops at the outdated `space` descriptor, as it must before the describe step.
- `remodel-hub` session published; the served-component check ran against the `remodel` playground.

## Changed files

- `🧑‍💻dev/🧪️tests/👥️two-human/`: `🟦️.ts`, `🧭️journeys/🟦️.ts`, `🧩️opened/🟦️.ts`, `🧩️opened/🔒️adapter/🟦️.ts`, `🧩️opened/🧬️schema/📏️policy.json`, `🧩️opened/🧪️tests/🟦️.ts`
- `🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts`, `…/🧮️reducers/🟦️.ts`, `🧑‍💻dev/🧪️tests/🧫️fixtures/🧮️program-matrix.json`, `🧑‍💻dev/🧬️schema/🔣️.json`
- `✏️s/🔌️plugins/📸️remodel/🧪️tests/🌐️browser/`: `🟦️.ts`, `🧭️journey/🟦️.ts`, `📋️report/🟦️.ts`, `🧪️tests/🟦️.ts`, `🧫️fixtures/👁️viewer.json`, `🧬️schema/👁️viewer.json`
- `T/🐍️hold-hub.ts`, `T/🐍️hub-api-probe.ts`, `T/🐍️publish-session.ts`, `T/🐍️served-components.ts`, `T/🐍️hub-laws.sh`, `T/🐍️hub-stage1-when-free.sh`, `T/🐍️build-os-hub.sh`, `T/🩹️dag-design-tokens-2026-12-23.patch`
- `T/🐍️hub-acceptance-run.sh`, `T/📓️hub-disk-plan-2026-12-23.md`, this note

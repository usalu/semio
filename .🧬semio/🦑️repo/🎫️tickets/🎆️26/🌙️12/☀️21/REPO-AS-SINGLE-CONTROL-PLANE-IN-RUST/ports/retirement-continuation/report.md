# 🪦️ Interrupted funded retirement: is it continued?

## Answer

Before this patch: **partly**. A crash in the middle of deleting is continued on the next pressure retirement
or partition retirement of the same allocation. Five situations stayed forever. No case was found, reading the code,
in which something foreign is deleted: deletion happens only under the renamed quarantine path, entry by entry, after
kind, inode, mode, device grouping and the two receipt digests were checked, and an unknown entry refuses the capsule.

`<dir>` is the capsule, `R` = `<dir>.funded-retirement.json`, `P` = `<dir>.funded-retirement.pending`,
`Q` = `<dir>.funded-retirement.quarantine`.

| step | crash after | on disk | before | with patch |
|---|---|---|---|---|
| 0 | child detached | `<dir>` complete | restarts | same |
| 1 | `P` created, partly written | `<dir>`, torn `P` | **forever** (parse throws) | `P` discarded, restarts |
| 2 | `P` written | `<dir>`, `P` | continued | same |
| 3 | `R` linked | `<dir>`, `P` = `R` | continued | same |
| 4 | `P` unlinked | `<dir>`, `R` prepared | continued | same |
| 5 | rename | `Q` complete, `R` | continued | same |
| 6-10 | backing, receipt, stage receipt, custody record, mount removed | rest of `Q`, `R` | continued | same |
| 11 | `Q` removed | `R` prepared | continued | same |
| 12 | terminal `P` partly written | `R`, torn `P` | **forever** | `P` discarded, absence recorded |
| 13 | terminal `P` written | `R`, `P` | continued | same |
| 14 | `P` renamed over `R` | `R` absent | continued | same |
| 15 | parent journal settled | `R` absent, no allocation | **forever**, and the next producer at the same directory could not open | stale `R` discarded at open |
| 15b | the same, seen by the cache catalogue | slot `retiring`, charge record with or without | **forever**, admission throws | slot closed |
| 16 | `R` removed | nothing | done | same |

Fifth: **after a remount or reboot** device numbers change (the capsule lives on a mounted image). The roster, the mount
entry and the creator witness compared devices exactly, so every step 2-13 was refused forever. They now compare with
the codebase's existing restart-proof rule (`bindNativeIdentitiesV1`: inode and mode exact, only device grouping).

"Continued" needs a later caller: volume pressure admission or a partition retirement. Nothing sweeps on its own.

## The eleven red test files

| file | verdict |
|---|---|
| `replay` | real fault: remount (above) |
| `🟦️.test` | two things: missing export (old, below) and a real fault: opening a capsule with a long path threw because the sidecar probe applied the retirement path limit. The limit stays on every transition |
| `continuation` | old: there is no classifier export; the decision is inline in `continuePersistentFundedRetirementV1`. The table now drives that function, one row per step. `🔣️continuation.json` (second copy of the table) removed |
| `📓️intent/🟦️.test` | old: sidecar names `.funded-retire*`, reading nothing returned null or threw (now `undefined`), roster rows carried `size` |
| `wiring` | old: port names are `resumeFundedChild`, `requireFundedRetirementCompletion`, `finishFundedChild`; the functions are wired |
| `settled` | old: message is `Unsettled funded retirement retained` |
| `completion`, `finish` | old: the functions now lazy-load their owner (`loadFundedRetirementV1`) |
| `resume` | old, same reason (plus the new discard port) |
| `funded-creator` | old: the body now uses `stampFrom(lstatSync(...))` |
| `successful-mounted-child` | old: the capture/require witness pair does not exist; the rule is `requirePersistentNativeSuccessfulChildRetirementV1`. Same table |
| `🔗️bundle` | old: wrote into a ticket folder that no longer exists |

## Product changes

`🪦️funded-retirement/🟦️.ts`, `📓️intent/🟦️.ts`, the command `🟦️.ts`, `🌱️birth/🧾️claim/🟦️.ts` (one comparison),
`💾️cache/💾️volume/🟦️.ts`, `💾️cache/📋️model/🟦️.ts`, `💾️cache/🧬️schema/🔣️.json` (`RetirementObservation`).
No export exists only for a test. Tables: `continuation.json`, `superseded.json`, `📋️model/🧪️tests/🔣️.json`.

## Verified, and not

- Copy, sandbox, `bun test`: command directory 38 of 39 files green. The red one (`📦️unpublished`) has no Python
  environment in the copy. New cache table 6/6.
- `birth`, `platform`, `cache`, `backends`, `fixed` suites: identical results before and after (17 files red both ways,
  not examined).
- Patch applied to fresh live files equals the tested copy byte for byte (`apply.sh` checks; `--apply` writes).
- **Not type-checked, not compiled, no real image.** Claim verification, kernel reader and mapping checks are stubbed
  in the crash table. The new branch in the volume callback is not executed by a test, only its predicate.
  Parent journal and cleanup acceptance after a real reboot were not traced.

## Left open

- A retirement finished by resume never removes the creator claim sidecar (read from code): one small file per
  interrupted retirement, blocking nothing.
- If a previous terminal record sits beside a never-created new capsule, the first recovery attempt throws and the
  second settles.

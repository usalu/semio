# What the collector does not take (31 December 2026, 15:00)

Only published records and the machines' own disk censuses were read (this morning 03:35 to 05:03, g1-m06 14:20). Nobody looked inside the folders. **The sizes count shared blocks several times** (on g1-m16: 256 GB counted, 215 used), so the real gain is smaller, perhaps much smaller. "+" = the count was not finished.

## Largest areas made by builds and sessions, in GiB

| Mac | Free now | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|
| g1-m06 | 10.4 | `~/.l` 60 | `~/t` 34 | `~/.cache` 10 | `T` (temp) 6+ | images 7.6 real |
| g1-m02 | 12.8 | `~/.cache` 18 | `~/.l` 18+ | compiler image 13.8 real | `Library/Caches` 16+ (partly apps) | `/private/tmp` 2+ |
| g1-m03 | 14.9 | `~/.l` 5+ | compiler image 5.1 real | `~/.claude` 5 (not a build) | `~/.cache/semio` 6.4 | set-aside folder 1.1 |
| g1-m20 | 15.2 | `~/.cache` 70 | `~/.l` 36 | `~/.mit-bestand` 16 | `/private/tmp` 9+ | compiler image 13.4 real |
| g1-m16 | 20.5 | `/private/tmp` 52+ | `~/.sbc` 38 | `~/.l` 33 | `~/.sbct` 18 | `~/.sbcp` 12 |
| g1-m07 | 23.2 | `~/.g` 27+ | `~/.l` 21+ | compiler image 9.6 real | `~/.cache` 6 | `~/.lv` 4 |
| g1-m15 | 25.0 | `~/.sbct` 21+ | `~/.l` 10+ | `~/.frz` 8+ | `/private/tmp` 6+ | `~/.frz-native` 5 |

g1-m01 (13.1) and g1-m12 (24.4) are low too; no census of them was read.

## The missing rules, largest first

1. **Private build trees of AI sessions in the home folder** (`~/.sbc*`, `~/.g`, `~/.frz*`, `~/t`, `~/.mit-bestand`; known since blocker g1-server-1420). No owner record, no budget, no collector. Rule: such a tree is made only at one declared place, with a record of owner, purpose and end; without renewal it goes. **Those that exist may hold edits found nowhere else**: compare with live first, secure what differs, then remove.
2. **Scratch folders of sessions in `/private/tmp`.** No rule knows them. Rule: a session's scratch folder goes when the session has ended and nothing was written for a day, after the same comparison.
3. **`~/.l`.** Only views named `*.checkout` older than 7 days go. Everything without a record is only reported. Rule: a folder without a record gets one when it is found, and goes when nothing uses it.
4. **`~/.cache` outside our own folder** (g1-m20: 70, among it `semio-wfc`). Counted nowhere by us. Rule: as 1.
5. **`~/.cache/semio` ("user-cache"), 3 to 11 GiB on every one of these Macs.** The collector counts it but has no way to clear it (`tier: null`). Rule: files unused for 7 days go, like the launcher's caches. What lies in it is not known yet.
6. **`r.orphaned`** (g1-m17 at least 16.4, g1-m08 0.6). The name matches no pattern (`birth-`, `torn-`, `-stranded-<ms>`). Rule: add it.
7. **Set-aside folders wait for a full disk.** The rule for `birth-`, `torn-` and `-stranded-` runs only below 24 GiB free. So they lie on every Mac with room (g1-m17 2.0, g1-m14 0.7). Rule: take them in every calm round.
8. **The emergency step takes the unit store first and leaves the rest lying.** Repaired in `what-was-set-aside-goes-first-stage`.
9. **The old git pack, 8 GiB on every Mac that has it.** Not a cache; a way of its own (`one-old-pack-goes-trial-2026-12-31.md`).

Rules 5, 6 and 7 are small and fit into the mesh release with 8. Rules 1 to 4 need a decision how unsaved text is recognised; that is the real work.

## Not known

- What the folders of rules 1 to 5 contain, who made them, whether a program uses them.
- How much room really comes back.

## Private copies of the repo on the Macs (added 15:30, from the saved censuses)

No Mac shows `~/.ff`, `~/.ffab`, `~/.ffbase`, `~/.ffm` or `~/.sv`. The same kind under other names: hidden or short folders with tens or hundreds of thousands of files. That they are copies of the repo is **inferred from number and size of their files**; nobody looked inside. Sizes in GiB with shared blocks counted fully; "+" = count not finished; each census names only its 30 largest folders.

| Mac | Folders that look like build copies (files) |
|---|---|
| g1-m16 | `~/.sbc` 38.1 (1,838,754), `~/.sbct` 18.0 (618,921), `~/.sbcp` 11.6 (481,742) |
| g1-m06 | `~/t` 34.1 (808,984) |
| g1-m15 | `~/.sbct` 20.5+ (345,952), `~/.frz` 8.5+ (357,557), `~/.frz-native` 4.9 (279,990) |
| g1-m07 | `~/.g` 26.6+ (1,174,827) |
| g1-m08 | `~/norm-frozen` 7.5 (226,708), `~/norms-web` 6.1 (225,525), `~/norms-web-cores` 3.7 (28), `~/norm-proof` 1.9 (842) |
| g1-m20 | `~/.mit-bestand` 15.9 (192,597) |
| g1-m11 | `~/.lp` 8.1 (477,958), `~/o` 4.9 (379,075) |
| g1-m10 | `~/semio-g1-m10-integration-2026-12-27` 7.4+ (195,138), `~/semio-gltf-work` 0.7 (31,715) |
| g1-m18 | `~/.dwg-work` 2.2+ (146,087), `~/raster-features-style` 0.7 (19,396) |
| g1-m02, m03, m14, m17, m22 | none above 0.3 |

**Named as backup or rescue, so never to be cleaned by a rule:** `semio-rescue*` (m06, m08, m18), `semio-*-backup-*` (m02, m06, m07, m10, m18), `git-index-backup…` (m02).

Not known: g1-m01, m05, m12 (no census read), m21 (its census was empty).

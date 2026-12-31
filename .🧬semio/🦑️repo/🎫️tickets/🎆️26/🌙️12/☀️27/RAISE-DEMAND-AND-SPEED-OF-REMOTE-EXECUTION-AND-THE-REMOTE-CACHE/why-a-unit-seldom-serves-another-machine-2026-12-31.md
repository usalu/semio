# 🔑️ Why a compiled unit seldom serves another machine

31 December 2026, 01:02. From the hub's store and the published records only. Instead of 20 units: all 21,142 units that lay in the store (`collect-stored-units.py`), 19,183 of them stored within 24 h. Scripts: `why-two-machines-differ.py`, `how-much-was-compiled-twice.py`.

Limits: the store keeps only a part (about 124,000 compiles in 24 h, 19,183 of them still there), mostly the newer ones. A unit that was taken from the cache leaves no second entry, so this looks only at the failures. 30 % of the dependency digests could not be followed; the figures for "done twice" are lower bounds.

## The hour was a low point

In 24 h: about 124,000 compiled, 67,000 from the machine's own store, 28,500 from the fleet (13 % of all). The 20 from the fleet were one hour.

## What differs (2,143 units that two machines or more stored; 19,861 pairs of machines)

| Lowest cause | Pairs | Share | Cure |
|---|---|---|---|
| the text of a compiled file really differs | 8,104 | 41 % | right as it is; shrinks with the backlog and unsent work |
| the files compiled are the same, but files NOT compiled differ (86 % tests) | 3,517 | 18 % | TypeScript |
| cause not visible, dependency gone from the store | 3,512 | 18 % | unknown |
| a dependency built with other features or cfg | 2,492 | 13 % | partly: how Cargo is called; no change of the key |
| only the mark "built in a snapshot" (`env:⟨snapshot-frame⟩`) | about 1,711 | 9 % | TypeScript, if the bytes are really equal; not checked |
| other compiler or platform digest | 489 | 2 % | tools of the machine up to date |
| rest | 35 | below 1 % | |

The files behind real differences are few and lie at the very bottom: `⏱️trace` and `🌱️value` lead the list. A change there gives every unit above a new key.

## The false difference, proven by recalculation

The source part of the key holds every file the scan of `mod …;` finds, also modules the compiler leaves out (`unitSourcesV1`, `🔏️key/🔗️sources/🟦️.ts`). Of 285 units checked on live, 227 have such files (1,794, of them 1,545 tests). Calculated from live's text the source part is exactly the one that at least one machine recorded in 279 of 285 cases; other machines, with the same compiled files, recorded another. By exclusion: they hold another text of the unread files.

## What a cure would save

| Key made of | Units done again | Compile time done again |
|---|---|---|
| as today | 0.0 % | 0.0 % |
| without the snapshot mark | 1.4 % | 1.0 % |
| only the files really read | 3.0 % | 7.5 % |
| both | 4.4 % | 8.5 % |

Of 19,183 units and 48,634 s. So 18 % of the pairs are false differences, but most of those units would differ anyway through another dependency.

## Units that are never stored

- The hub, since 26 December: 1,081 of 16,055 left out because a macro library records files (`observes-compiler-resources`). Intended.
- g1-m08, 24 h: 23,304 compiled, 8,103 stored; 2,909 "entry gone before the upload", 1,191 "upload expired".

## g1-m16

**Corrected 02:38:** "did not ask the cache at all" is wrong. The counter is written by the cache program itself, so the units ran through it; what was off is, inferred, the fleet part. The missing `r` means nothing. See `m16-without-cache-and-m08-lost-uploads-2026-12-31.md`.

620 compiled in the hour, 0 stored, and also 0 lookups that missed: these compiles did not ask the cache at all. Its records give no reason. Beside it, no proof of a link: its partition list has no `r` (where the unit cache lies), and it reports that its `dependencies` image needs 27.9 GB with 19.0 GB free. Now, at 00:55, it compiles nothing.

## Would a key made of the dependency's interface help? (question 3 of the main session, 01:07)

**Where it stands** (`interface-cutoff.md`, 27 December): the mechanism exists, for dependants that only emit metadata (`check`). It has had no effect since 7 December, because `-C lto=off` excludes every such unit. The repair lies ready as `interface-lto-off-HOLD-stage`, held because the canary (one restore in 32 compiled again) is described but never called. Both sessions then: small gain, 1.7 % at most for `check`, 0.6 % for code.

**Upper limit, calculated on the 19,183 units of 24 h:** if a change inside a dependency never counted, 4,315 units (22.5 %) and 9,978 s (20.5 %) would be work done again. With the two repairs above it is 25.8 % and 25.2 %. Lower bound as before: 30 % of the dependencies cannot be followed. Of the units in the store only 1,578 of 19,183 are `check` units; nearly all of the gain would lie in code units, where the mechanism does not exist.

**How often does a change leave the interface alone?** Measured with the function in the code (`maskRustSourceV1`, `interfaceDigestV1`) on the texts still to be had:

| | Count |
|---|---|
| changes of a crate with all texts at hand | 29 of 317 |
| of these: interface equal by today's rule | 0 |
| pairs of one file with both texts | 38 |
| only comments or layout | 1 |
| only function bodies, but today's rule may not hide them | 6 |
| something outside function bodies | 31 |

The rule is narrow for a reason: a body that holds a closure or an item renumbers the later definitions, and a dependant then called the wrong function (measured earlier).

**Estimate:** at best 7 of 38 (18 %) of the changes times 20 to 25 % of the time gives 4 to 5 %, with a rule that does not exist yet and must be proven safe; with today's rule about nothing. Small sample, some changes counted in both directions.

**Two crates carry much of it:** `value_retirement` and `trace` are the lowest cause of 3,605 of the 8,104 pairs with really different text (45 %), with six texts each in circulation within a day. The same text on all machines removes this without a new key.

Checked again at 01:06: comparing by content instead of path gives exactly the same tables. Scripts: `interface-measure-texts.py`, `interface-measure-mask.ts`.

## g1-m16, second look (01:20)

**Corrected 02:38:** "did not ask the cache at all" is wrong. The counter is written by the cache program itself, so the units ran through it; what was off is, inferred, the fleet part. The missing `r` means nothing. See `m16-without-cache-and-m08-lost-uploads-2026-12-31.md`.

- The 620 units came from `components describe cad --profile release --facet model`, 30 December 08:57 to 09:36 and 21:58 to 22:36 (process list of the recorder, minute records of worker-readiness). Both times nothing stored, restored or missed.
- By reading, that command does set the unit cache (`components-describe-asks-no-cache-2026-12-31.md`). On g1-m07 (stdio, gis) and g1-m11 (lowpoly) the same kind of command looked up and stored in every window of 13 hours.
- On g1-m16 uncached units also appeared at 08:41 to 08:52 (127) and 10:11 to 10:19 (73), during two other `describe` commands. Inferred: it lies in that machine. Not proven; its build log decides, asked of worker-readiness.
- Own task: a build that runs without the cache says so once and is counted.

## The interface question counted in pairs, with its error (31 December, 02:26)

Asked by the main session: of the 19,861 pairs, how many keys would become equal if a dependant counted its dependency's interface instead of its text? Script: `how-many-pairs-an-interface-key-joins.py`, on the same `units.jsonl`, 24 h.

| Key | Equal pairs | Compile time (cheaper of the two, 13,195 s in all) |
|---|---|---|
| as today | 1 (0.0 %) | 0.0 % |
| both key repairs, no interface | 447 (2.3 %) | 3.5 % |
| dependency by its interface, **upper limit** | 4,867 (24.5 %) | 21.1 % |
| the same with both repairs | 6,391 (32.2 %) | 33.1 % |

The upper limit takes every change inside a dependency as invisible. Measured share of changes that really are:

| Rule | Share of changes | 95 % range (Wilson) | Pairs of the 4,867 |
|---|---|---|---|
| today's interface rule | 0 of 29 | 0 to 12 % | 0, at most about 570 |
| a wider rule that ignores all bodies and layout (does not exist, not proven safe) | 7 of 38 | 9 to 33 % | about 900 (4.5 % of all pairs), range 450 to 1,630 (2.3 to 8.2 %) |

The range holds only the error of the small sample. Not in it: the texts still at hand are not a random choice; a pair with several changed dependencies becomes equal only if all of them keep their interface, so the figures are rather too high; 30 % of the dependency digests could not be followed, so the upper limit is rather too low.

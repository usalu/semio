# 🔎️ The 75 other red files: product fault or outdated test

23 December. Every verdict rests on logs, source and git history. **No test and no build was run.** Details: `reds-host-capacity.md`, `reds-resident.md`, `first-look-reds.md`. Where this file differs from the first two, this file is right.

A file can appear in more than one section, because its cases can have different causes.

## 1. Product faults with a patch

Smallest first. The patches do not depend on each other. Each applies alone to live, all nine together with `second-look.patch` too. `growth-jobs` contains Rust.

| Patch | Files | Fault | Repair | Red file |
|---|---|---|---|---|
| `reclaim-exit` | 1 | A disk reclaim waits only for the exit events of its child. If they are lost, it never ends. Cause inferred from the code. | The process table is asked every 250 ms; after 2 s without an exit event the run ends. | a00e7357 |
| `loan-line` | 1 | A run on the borrowed light lane is not told that it got 1 of 8 jobs. | The same line as for every other reduced start. | 427a1e59 |
| `parent-command` | 3 | The parent command is read in the C locale and shows `M-pM^_…` for emoji paths; it is cut inside a character. | UTF-8 locale, cut by character. Shown with a real `ps` call. Also corrects the outdated text in the test. | d9c3ef50 |
| `language-source` | 3 | Two places keep their own list of language variables. | They use the language protocol. | 2621e5aa |
| `cache-homes` | 2 | Three cache folders are undeclared and are collected after 7 or 14 days. Dashboard history and undelivered ticket commands cannot be rebuilt. | Three declared areas; the native budget rises from 9.4 to 10.5 GiB. | c49708a0, 4cf78e35 |
| `start-rows` | 3 | The client looks for a starting service in the runtime folder; the rows are in the exits folder. A second service can start. | Both readers use the exits folder; the handover test checks it. | none, found by reading |
| ~~`coalesce-closure`~~ | – | Since 15 December a plain `run` selects a `closure`, but only `tasks` were merged. | Fixed in live by `T/ports/slice-coalesce`; the patch here is deleted. | 7893501b, 41a35690 (one case) |
| `growth-jobs` | 6 | A growth that does not fit keeps all 8 jobs on the memory of about 4 and can push the host into swap. | It keeps the jobs the free memory carries, at least one. TypeScript, Rust and shared vectors. | 058b30c0 (g34), 09d61aaf and cee032ad probably in part |
| `cause-import` | 7 | Disk recovery reaches into the `test-file` module through one import. | `🩻️failures` moves to `🩻️test-failures`. | 002790b9 |

Two corrections to `reds-host-capacity.md` P1:
- The reason stays `shrunk`. `reduced` would print the wrong sentence.
- A growth never waits because one job does not fit. The vector `run-many-upgrade-takes-its-minimum-on-a-16-gb-host` demands a start at the declared minimum.

Already live: e3e17d6a (`capacity-entry-routing`). My `entry-weight.patch` is therefore deleted.

`🚀️start/🟦️.test.ts` should also check the exits folder. `resident-log-place/2-unwritable-log.patch` changes the same line, so this waits until that patch is live.

## 2. Product faults that need a decision

| Fault | Question | Red file |
|---|---|---|
| The light lane admits small requests without looking at free memory or the swap stop. It is documented that way. | Shall it also require free memory and no swap stop? Recommended: yes. | af7b6125, 82015084 |
| `repo format` cannot work: the registry pins prettier, but `package.json` never had it. | Add the dependency (a download, needs the user's yes) or remove the entry? | 703241bc |
| The runtime cache has no bound: `enforceRuntimeCacheV1` has no caller and no policy. | Who wires it? Plan: `art18-runtime-cache.md`. | 111781be |
| `acquireDependencyEnsureTurnV1` has no caller except its test. | Wire it into `dependencies ensure` or remove it? | 230880b4 |
| Cargo orchestration asks for exactly 1024 MB, so it counts as small and is never offloaded. | May it use the light lane? | 82015084 (4 cases) |
| Wait line: "lower --memory to at most 0 MB" when nothing is free. | Wording only, no patch yet. | seen in 6dc07d44 |

## 3. Outdated tests

| Red file | New expectation |
|---|---|
| f29c8bb8 | the test must supply `sealed` |
| 73b94463 | `--locked` is part of the call |
| 554b9108 | leave out class `cache-gc-instance`; the call has `sourceRoot` after `workspace` |
| 230880b4 | 228 sites, the new ground class, `retained-rust-worker-nonces` acknowledged |
| 364c74bf | `--language` instead of `--lang` |
| f1471a8e | new wording |
| 122278f8 | new digest of `NamespaceTicket` |
| b8387c5a | a busy gate is waited for; read folders only; the fixture policy needs `allowed: []` |
| 3d89b96f | the groups `tests` and `wasm` exist |
| d4202faa, 6dc07d44, 9c5e5bb6, b6dcc725, fd2200ce, 0f070e05, ec0cd505, 94e93e6c | `reds-host-capacity.md`, section 2 |
| 058b30c0, cee032ad, 82015084 (their other cases) | `reds-host-capacity.md`, section 2 |
| 81cdc4b5, 53cf8688, 974f3eb8, 4b7c869b, 885ad026, 5bb3515c, fa70f7f3, a4ed6335, 183acf74, 8775569f, ba7bc9eb, 5fa49d19 | `reds-resident.md`, section 2 |
| c3ebf314 (one case), 41a35690 (two cases) | `reds-resident.md`, section 2 |

## 4. Environment of the run

- 3433af9d, 8a48eb10, 95a39072 and probably f873cbf6: the scratch folder lies inside the repository, so cargo reads its settings, and the tests choose another toolchain than the pinned one.
- 97378f06: `SEMIO_LANGUAGE=en` was set. 239ba003: old installed `repo`. c4bd388c: time limit under load.
- c49708a0 also has a `git grep` with a limit of 15 s.
- 097dbff4, 3bd854ef, b1173b87, c3ebf314 (other cases), ecae4b33, ba9bda00: sandbox, long temporary path or missing `bun`.

## 5. Probably green already, run again

70a14960, 991f722a (orphan notice), 8297e245, 96ffde7c, 1d48f5b5, c73b75bb, 363438f8, f385415b, 6fc96636.

## 6. The 11 files that were open

Details and repairs: `reds-open-host.md`, `reds-open-resident.md`. Judged by reading; f3be530b also by a small simulation outside the repository. Nothing was run.

| Red file | Verdict | Certainty | Cause and next step |
|---|---|---|---|
| 66851131 | **product**, patch `alone-restart` | 85 % | A load that runs alone lost its precedence at every restart, so the load behind it could overtake it. It now keeps it over the short pause and gives it up for long waits and at the end. The test uses a longer pause, so it is red on the old code every time instead of sometimes. |
| 41a35690 (growth) | **product**, two faults | 90 % | One is live (`regrow-books-need`), one waits (`lapsed-growth-counts`). |
| f3be530b, law 1 | **product**, decided: the least rises; patch `T/ports/learned-minimum` | 90 % | A run that is known to need 7168 MB may start with 2928 MB, because its least stays at the declared 2304 MB. Two such runs exceed the memory of the host. Recommended: let the least grow with the learned need (here 4608 MB). Such runs then wait longer on a busy host. Rust twin and shared vectors change too. |
| 991f722a (leftover handle) | product, already repaired | 95 % | `lingering-run`, live. |
| d79bc8d3 | open, probably product and repaired | 60 % | The exit event of a child was probably lost; handled since 18:44, after the log. One run decides. |
| 98c14a72 | open | 55 % test | The test hides why the run failed. One run with its output shown decides. |
| f3be530b, laws 2 and 3 | test | 95 % | The "previous" policy of the test already has the two run slots. |
| cee032ad (bounded projection) | test | 75 % | A fresh holder counts only half of its 5200 MB during its first 30 s. |
| df211d68 | test | 85 % | The command takes a capacity grant before it creates the job; under critical pressure that never comes. |
| 1f53e39e | test | 90 % | The slot is taken after the grant, as `queue-progress` demands. |
| 13e1636d | test, already repaired | 85 % | `service-reds-2/reservation-shrink`, live. |
| ac697553 | test | 75 to 85 % | Two cases: `service-reds-3/stale-grant-cases` (waits). Third case: a load that runs alone may ask for 2048 MB. |

Order: apply `service-reds-3/regrow-at-the-last-cut` before `alone-restart`; the other way round it does not apply.

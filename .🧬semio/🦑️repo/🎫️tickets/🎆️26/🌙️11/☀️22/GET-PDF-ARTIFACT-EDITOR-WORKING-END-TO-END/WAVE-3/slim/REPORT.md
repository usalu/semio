# 🪶️ Slim PDF component for pdf.semio-tech.com (2026-12-24)

`T` = the ticket folder, `S` = `T/WAVE-3/slim`. **No Rust was compiled. Nothing in the live tree was changed**; everything is a patch or a new file in `S`.

## What the component contains

`semio-hub-stdio-pdf-1-7-editor-prototype-component` (new, `🌎️hub/…/📘️pdf/🧩️pdf17-editor-prototype`): the `stdio-pdf` identity with one app, `s.stdio.pdf@1.7/*#editor`, and the PDF artifact declaration. No 1.4 apps, no viewers, no other 1.7 subsets.

The declaration (`definition()`) still brings the codecs and vocabularies of every standard and subset; only the app runtimes leave. Removing more needs Rust changes.

The smallest existing unit, the 1.7 editors shard, serves 7 apps, so a one-app crate was added. It is selected with the existing `prototypeComponent` mechanism of the variant (as `stdio-xlsx` does).

| Dependent | Effect |
| --- | --- |
| Full aggregate, shards, hub release | Unchanged. The crate has no `component-kind`, so discovery and the factory roster do not see it |
| `factory-codec-owner`, `factory-creation-target`, `factory-shards` | Untouched; only the release factory reads them. New documents use the codec of the loaded component |
| Laws that count shipped apps | Read the committed descriptor of the aggregate; unchanged. The slim crate commits no descriptor pair |
| Viewer switch, `?role=viewer` | No viewer in this component: the shell keeps the editor. If the site needs a viewer, add one `viewer::<Pdf17Viewer>` row (estimate +10 MB code) |
| Open file | The entry now offers PDF only (below). A `.pdf` of any version already routes to `@1.7` (the catalog declares no content sniff; checked) |
| Dev server of `stdio-pdf-1-7` | Also builds the slim crate from now on (the mechanism applies to every prototype build of the variant) |

## The tests crate

**There is no dependency edge to remove, and the premise in `CORE-SIZE` was a misreading.** `…-pdf-tests`, `…-pdf-tests-2` and `…-pdf-pdf-snapshot-value-tests` are path-preserving carves that hold production code (mutations `move_page`, `resize_page`, `replace_page_text`, `set_page_size`; SQLite admission; `base::io`; viewers of 1.4 and 1.7). Their test files are all `#[cfg(test)]`. Measured on the staged core: no test function name occurs; the `tests` strings are panic paths and embedded source text of production modules.

Cutting an edge would break the build. The clean fix is to move those modules into crates with honest names (some 30 manifests and many locks). It saves no bytes and was not done.

Side finding: the core's data section embeds Rust source text (`include_str!` of `.rs` files). A later size item, not measured.

## `stdio` core

The pinned editor never activates `stdio` (it activates on `s.stdio.md` only). To make that certain, the entry passes a PDF-only format catalog, and `build-pdf-site.ts` removes `stdio`'s bridge, glue and cores from the built site. Its descriptor stays, because the boot reads it. Saves about 47 MB of deployed site, no download. The site build also no longer requires a fresh `stdio` module.

## Compile settings

| Setting | Today's shipped module | Slim | Passed by |
| --- | --- | --- | --- |
| opt-level | `s` (component crate `1`) | `s` | unlisted crate: no package override |
| LTO | **off** (listed in `componentLinks.prototype.lean`; `CORE-SIZE` said thin) | thin | unlisted in `lean`, so the prototype default |
| debug assertions, overflow checks | on | off | new list `componentLinks.prototype.shipped` |
| strip | symbols | symbols | component role |
| panic | abort (target default) | abort | |
| location detail | full | full | see below |

`slim-rust.patch` and `slim-ts.patch` add `cargoProfileAssertionsV1` (TypeScript and the Rust mirror): assertions go off only when **every** selected package of a component build is in the `shipped` list. Build command and profile name stay `prototype`, so the receipt, the module root and the site build match as they are.

Why not other routes: `--configuration=release` would stage a release module into a release products root that does not exist (engines, fonts); `repo cargo` refuses user `--config` selectors and `CARGO_PROFILE_*`; `RUSTFLAGS` replaces the authored flags and is refused for `share-generics`.

**Recompile.** Other sessions' builds keep their settings and artifacts (a profile change gives new unit hashes). The slim build itself compiles **the whole wasm32 closure again**; host build scripts and macros are reused. Estimate 1 to 2 h at 3 jobs and several GB of disk (the last prototype describe of both components, 2100 units, took 107 min).

Apply the profile patch while no other build runs: an unpinned `repo cargo` process refuses a profile policy that changed after it loaded.

**Not done: smaller panics.** The pinned `nightly-2026-07-20` supports `panic="immediate-abort"` and `-Zlocation-detail=none` (checked with `rustc --print cfg` and `-Z help`), but neither can be passed today without affecting others:

- Location detail is only a rustflag, so it would go into `[target.wasm32-wasip2] rustflags` of `.cargo/config.toml` (every session's wasm build recompiles) and into the flag admission schema.
- Immediate abort needs a `panic` selector in the profile policy (its verifier rejects extra keys), `-Zpanic-immediate-abort` and `-Zbuild-std=std,panic_abort`. Std from `rust-src` under the repo's provenance receipts is untried, and guest panics lose their message, in the very build that first runs wave 3.

Its gain is not measured. The names link below will show how much the panic and format code weighs.

## Expected size (estimate)

| | Code | gzip |
| --- | --- | --- |
| Shipped aggregate (measured) | 289 MB | 44.1 MB |
| 1.7 editors shard, older sources (measured) | 159 MB | 24.9 MB |
| Slim, before the profile changes (estimate) | 95 to 105 MB | 15 to 17 MB |
| Slim, as built (estimate) | 70 to 105 MB | 12 to 17 MB |

Basis: the three shards against the aggregate give a shared base of about 83 MB and about 11 MB per editor app; gzip uses the shard's ratio. The shards are older and lack wave 3. The effect of thin LTO and of dropped assertions is not measured.

## First build (replaces `build-slim.sh`, `stage-slim.ts` and the `slim-*.patch` files, which the integration took over as `integrated/slim-app.patch`)

The route is the note session's: plain `repo cargo` from the live tree into the shared lane, then its staging functions, with the descriptor read from the module itself.

| File | What |
| --- | --- |
| `T/wasm-slim.sh <package> [shared\|small] [link\|names]` | Links under `gate-run.sh`, books 3072 MB, retries on temporary memory refusals |
| `T/stage-component.ts stage <package> <capture> [--plan]` | Transpile, module `describe()`, publish |
| `slim-lock.patch` | The one line `slim-app.patch` misses in `🌎️hub/Cargo.lock` (the self-test's `semio-framework-async`; its dev-dependency is already in the patch). `wasm-slim.sh` would also repair the lock itself |

```sh
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END"
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY="$HOME/Library/Caches/semio/state/3f08bbea" SEMIO_LANGUAGE=en
P=semio-hub-stdio-pdf-1-7-editor-prototype-component
python3 "$T/WAVE-3/integrated/land-wave3.py" apply
patch -p1 -F0 --forward --no-backup-if-mismatch < "$T/WAVE-3/slim/slim-lock.patch"
CARGO_GATE_PRIORITY=2 sh "$T/gate-run.sh" pdf-slim sh "$T/wasm-slim.sh" $P shared
repo tools exec --light bun -- "$PWD/$T/stage-component.ts" stage $P "$PWD/$T/🗑️generated/wasm-pdf/$P.json"
repo capacity run --memory=3072 -- repo tools exec --light bun -- "$PWD/$T/build-pdf-site.ts" build prototype
# optional, a second link for the per-crate attribution:
CARGO_GATE_PRIORITY=5 sh "$T/gate-run.sh" pdf-slim-names sh "$T/wasm-slim.sh" $P shared names
```

**Do not run `land-wave3.py apply-profile`.** `repo cargo` renders the profile with the Rust policy compiled into the installed repo CLI, so `slim-profile.patch` changes nothing until the CLI is rebuilt, and from then on it would recompile the closure unasked. The "Compile settings" section above assumed the TypeScript route; the real selectors (note's capture) are `profile.dev` with opt `s`, thin LTO, `strip=symbols`, assertions and overflow checks on.

| | `shared` (quick) | `small` |
| --- | --- | --- |
| Settings | as every prototype component | plus assertions and overflow checks off for packages outside the hub workspace |
| Reuses lane `p1a359` | yes, framework units | no: new units beside the old ones, none invalidated |
| Time (estimate) | 40 to 75 min, of which link 12 to 20 | 1.5 to 2.5 h |
| Disk (estimate, 18 GB free) | +1 to 2 GB | +4 to 6 GB |
| File, gzip (estimate) | 100 to 135 MB, 15 to 20 MB | 85 to 120 MB, 13 to 18 MB |

Time basis: note's build in this lane took 15 min for 996 units with 12 min of link; the PDF crates are not in the lane. The link may take 6 GB although 3072 MB are booked, and the aggregate PDF component is linked without LTO, so thin LTO of PDF code is untried.

## Checked without compiling Rust

| Check | Result |
| --- | --- |
| `wave3.patch` then the three patches on copies of the live files, no fuzz | ok |
| Profile policy tests on a patched copy, including the new law | 25 pass (live: 24) |
| `regular-wasi-lean` profile tests on the patched copy | 9 pass |
| Prototype declaration resolves against production on a patched manifest tree | ok; assertions `false`, lto `thin` |
| `Cargo.lock` entry | all 11 dependencies exist once in the hub lock |
| PDF-only catalog filter | yields `.pdf` only |
| `attribute-names.py` | synthetic core and component with names; the real stripped core gives 622,795 functions, 288.0 MB |
| `build-pdf-site.ts` | parses only |
| `stage-component.ts --plan` and `linked` on the note session's real capture | resolves package, module root, transpiler, vendor shim; copies the 132,897,461 byte wasm |
| `wasm-slim.sh` | `sh -n` only |
| `small` (user `--config` package overrides accepted by `repo cargo`) | **not verified**: a unit-graph dry run waited behind the note build and was cancelled |

Not run: `cargo metadata` (queued behind the note build, then cancelled), any Rust, the variant's route test, the Rust mirror of the profile policy, staging, the site build.

## Check in the first build

1. The crate compiles (one-variant `dyn_enum_close!`; unused-dependency warnings are possible).
2. The compile lines show `debug-assertions=off` and thin LTO, and peak memory of the LTO link stays within the 5120 MB booked (`PDF_BUILD_MEGABYTES`). Thin LTO of this component has not run before.
3. The descriptor lists exactly one app (staging refuses otherwise), and `component:` shows the size.
4. Journey: boot, new, save, reload, open `two-pages.pdf`, open a PDF 1.4, no 404; try the other features of wave 3 that could reach `stdio` or a viewer.
5. The second link really relinks only the final crate, and `slim-attribution.txt` has `unnamed 0`.
6. With assertions off, watch for behaviour that only a `debug_assert!` or `cfg(debug_assertions)` path provided.

To keep assertions on for a first diagnosis, empty the `shipped` list in the profile schema (its new test then has nothing to check). The crate builds with assertions and thin LTO.

## Own lane (supersedes "Reuses lane `p1a359`" above)

The tool gives a command the free lane whose record has the same workspace and crate set (`warm`, `plan_acquire`). `wasm-slim.sh` clones `note-lane-keep` into `b/r/m/u/l/pdfslim`, records `crates=[package]` and its `crateKey` there, and only reads the note lanes. It stops with exit 9 when the log names another lane, when `proc-macro2`, `syn` or `serde` compile (`shared` only; `PDF_ALLOW_COLD=1` overrides) or when under 8 GB are free. After success it keeps `pdf-lane-keep`; older keeps are renamed, not deleted.

A new lane path should still be warm. Measured: all 1558 units that two lanes at different paths both hold have the same unit hash. Absolute lane paths occur only in rustc's `out/*.d` files and in build-script `run/root` files (Cargo rewrites those after a move), not in fingerprint files; `checksum-freshness` compares contents. Not tried with a moved lane.

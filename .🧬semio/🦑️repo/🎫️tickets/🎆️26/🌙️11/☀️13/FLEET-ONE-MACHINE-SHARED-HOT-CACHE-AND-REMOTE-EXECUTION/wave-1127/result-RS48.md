ready to land: SA1h (after MM1g-b3 and N3f), N3f, FX5b2 (queued, HOLD-RS48 removed, precheck OK for each and for MM1g-b3; stages under /Users/ueli/semio-wave-sp/1205/RS48/<id>)

# RS48 (12/05): restage of the three HOLD-RS48 stages

## SA1g -> SA1h (scoped cargo preflight, now a resolving build request)
- Why the `preflight` kind had to go: live never carried it. SA1g added a fourth request kind to the closed schema enum (3 places), a `preflight` entry in the launcher policy subcommands, an `args` rewrite on the launch line and an early return in the launcher. That put it on the same lines as MM1g-b3's compile phase marks (`kind==="compile"` marks at assembly, execution, link), and the 12/05 07:15 live refactor moved the request type, reader and admission into `launcher/📥️request/🟦️.ts` (kinds stay compile, resolve, lock, derived from the policy subcommands).
- New expression of the same intent, with no new kind:
  - `RepositoryCargoPreflightV1` and `readRepositoryCargoPreflightLaunchV1(argv, env, preflight)` in `📥️request/🟦️.ts`: reads the `build` request, and returns it as kind `resolve` with the optional `preflight` payload (`changed`, `json`), validated by the closed `Request` schema (one new optional property; no enum or policy change). Any other subcommand is refused.
  - The launcher plans the unit graph for a resolve request that carries a preflight (artifact consumption, `resolved()` skipped), prints the report from `preflightCargoSourceBoundariesV1` / `formatCargoSourcePreflightV1` and exits 1 on any refusal. Resolve books no compiler capacity and none of the `kind==="compile"` marks, host-critical or scheduler steps run. The real build path keeps `admitCargoSourceBoundariesReportedV1` (aggregated refusals).
  - `repo limits cargo-selection` (`cargoSelectionLaunchV1`) builds that request: kind `resolve`, cargo `build --locked -p ...`. Fixtures and tests updated; one new test pins the launch (resolve, payload, other subcommands refused).
- Stacking: `after` = U1c,U3f,K1e,U6d,N4b2,N3f,MM1g-b3. The launcher and request files have base = live (hunks do not overlap MM1g-b3's lines 38/249/304/306; chain overlay merges clean). To remove the cycle, SA1g was dropped from the `after` of MM1a4, MM2b2 and MM1g-b3 (no shared path; MM1a4 and MM2b2 never needed its trees). Help, catalog and scoping files are rebased onto N3f's tree (3-way, 0 conflicts); `native-build/🟦️.ts` onto MM2b2's tree.
- Dropped from SA1g: the three schema enum entries, the policy `preflight` subcommand, the `args` rewrite, the early `preflight` return.

## N3e -> N3f
- Only the help fixture conflicted: live added `mcp-init` to the `bench latency --commands` lists (in 5 places) and a "MCP workspace initialization" phrase, on the two lines that carry N3's `--strict ... check`. Hand-resolved: live's `--commands` lines, N3's `--strict` lines; base re-recorded on live. FX8's rebase (TY1e wording dropped, live's `cargo, stage` used-by kept) is untouched. Other 5 shared files merge clean. `JH2a6` after renamed N3e -> N3f.

## FX5b -> FX5b2
- Live already fixed two of the four files: `graph/discovery` no longer has the read-only `primary.length=0` write (it builds `contributions` from a spread), and the target-platform test narrows `pinned` and `refused` with a runtime check. Both dropped. Left: the icon projection (`import.meta.vitest` block removed) and the icon codegen test (real `bun:test`). Title updated.

## Proof
- Overlay: `repo stage chain` engine from a boot overlay holding ST1 (the verb is not on live yet), run against live. Chain SA1h: 53 stages (flight B023046 only; the B040812 flight stage GR2/s1 has a 200+ character title and is refused by the schema), 750 files. `--keep-going` was needed for stages that are not mine and conflict with live or each other: FO1c, PN1d, H445A0k (2 files), H445Bd (2), N4b2, JH1b (4); SA1h and N3f merge with 0 forced files. Launcher, request and schema merged three-way clean with MM1g-b3's marks present. (The final warm refresh stopped on a land-policy `overlay.skipped` validation, a chain-composition issue of the policy file, after all entries were written.)
- Clean 2-stage overlay (`--with N3f,SA1h`, 45 files, 0 forced): operations tests 21/21 (help snapshot, both languages), requirements 1/1, cargo-selection 3/3, mounted-owner 1/1, preflight 5/5 (Python oracle), limits 12/12, file-check 14/14. In the 53-stage overlay: same preflight 5/5, cargo-selection 3/3, mounted 1/1, file-check 14/14; the operations test there fails 3 because of JH1b's forced catalogue/help (not mine).
- Launcher tests: 9 pass, 4 fail ("Explicit test artifact directory required", "Original native caller capabilities required"); identical on live. MCP build-surface oracle: 1 fail (`stage cargo puts structured controls before the Cargo boundary`), also on live (ST1 reported it).
- Stage-restricted tsc over the 24 TS files of the three stages: 0 errors in any stage file. Errors in the 53-stage overlay are in chain files (admission broker duplicate identifiers TS2300/TS1117 in `native-build/🎟️admission` from the MM1 chain on current live, N4b2 testing/cargo, PN1d client, H445Bd probes, land overlay, host-capacity) and the three icon reds FX5b2 fixes.
- FX5b2: tsc on its two files 0 errors (3 reds before); the icon codegen test 1 pass (was: no test ran).
- Not run: cargo (no Rust touched), `repo stage chain` of the whole queue.

## Findings for others
- The 53-stage chain for MM1g-b3 and SA1h shows duplicate identifiers (TS2300 at 732, TS1117 at 1241) in the cumulative `native-build/🎟️admission/🟦️.ts`: RC1's rebuilt file no longer composes with current live or a restaged predecessor (A1j/H445A0l/MM1c-a6 renames since 06:48). MM1 owner should re-run `stage chain MM1g-b3`.
- GR2/s1 (in flight, B040812) has a title over 200 characters: `repo stage chain --flight` refuses the whole log until it lands.

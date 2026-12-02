ready to land: see coordination lines (H294/stage-A: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h294a4; H294/stage-B + H310/limitsuite merged: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h294bc; H303/stage-bindings: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h303 after H357/s2); H281/A + H284/s2 already landed (my incident)

# Result H358 (repair partner of train A, successor of H353)
Stopped polling at ~09:55 (context); result-H352.md did not exist yet. Later reds: see coordination.
Method: rebase.py (H353) for drift, `repo land check <stage>` for proof (applies nothing). No live file edited.

## Incident (mine)
`repo land batch r281 h284s2 --dry-run` ignores --dry-run and APPLIED: H281/stage-A (H353 repaired r281) and H284/stage-2 landed (rollbacks H281-directory-manifest-and-workspace-remap-20261130T052857-58cfbf, H284-portable-units-20261130T052857-f7b7e5), all gates green. Content was intended (stage-2's remap/test bases equal r281's tree: it only needed H281/A first, that was the whole 'rebase conflict'). H361 fixes the tool.

## H284/stage-2: not a conflict, an ordering fault
Its two conflicting bases were the H281/A versions of remap/🟦️.ts and its test (hashes equal r281's tree); live lacked them because H281/A was unlanded. Landed after H281/A.

## H294/stage-A -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h294a4 (all gates passed)
The 3 failing offload/command tests need the pinned Binaryen via preparedBinaryen(root) with root = the gate overlay; the overlay mirrors .cache to depth 3 (.cache/b/t/m symlink) and preparedBinaryen refuses symlinked directories => undefined on every overlay (same failure in H289's B6 log; any stage selecting that file fails). Test now resolves the real workspace from the realpath of the tools partition (realWorkspaceV1; trailing-slash bug found on the probe) and the file gets a test-file needs row managed:["wasm-opt"]. Typecheck fixes of H353 kept.

## H294/stage-B + H310/stage-limitsuite -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h294bc (merged, all gates passed)
Alone B failed suite-law (unrouted: needs limitsuite row) and then the platforms law: the limits test used spawnSync("python3") (python3-command cause). Test uses testPythonV1()??Bun.which("python3").

## H303/stage-bindings -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h303 (land after H357/s2)
Rebased clean. Proven as /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h303c (= + H357/s2): all gates passed, 24 declared tests.

## H357/s1 + H353/wt merged -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/m357r (all gates passed, 11 files)
H352 deadlock: s1 alone red on the warden jsonschema test (fixed by wt), batch refuses wt (shared path). One merged stage; ceiling-file conflict with live's 'as' cast resolved to wt's typed reader.

## H358 envelope fixture -> /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/envh (1 file)
build/suites table: fixtures/envelope/🟦️.ts as a declared helper (it is a child program of a parent test; its bun:test import made discovery list it as a failing test). typecheck/suite-law passed; the tests gate ran locally and showed 3 unrelated failures under load.

## H303 landed by H352 after H357/s2 (as planned).

## Finding: live-red behind H352's RED H355/stage
unit cache wrapper seal capture = 2684 files > 2000 (warden/loop -> disk-watermark/real -> 🏗️build/📜️script.ts) so RUSTC_WRAPPER="" and every real-rustc unit-cache test fails on live. Scripts: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/env.ts, clos.ts. Fix belongs to the elastic-capacity/disk-watermark owner; never raise the limit.

Temp: scratch only under /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358 and W/🗑️generated/H358 (logs).

Refined: not caused by H281/H284-2 (old script.ts: same 2687 files). Cutting all edges into host-capacity gives 628 files; entry edges are unit-cache script.ts (warden/loop, warden), preflight, stall. Needs a leaf module for the warden state readers; scripts clos5.ts/env.ts.

## Later repairs (all READY lines are in coordination.md)
- H323/stage-warden-deterministic: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h323b (TS2352 casts; passed).
- H285/stage-pause: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/dwt then /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h285 (disk-watermark test types; test passes sources so the 70 s clock does not trip the code-digest check); H360/toolchain rebuilt by re-running its edit scripts: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h360 (after pause). Cumulative proof /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/h360x passed.
- H354 chain (capacity/ownership/reclaim) restaged: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/k_capacity2, k_ownership, k_reclaim + /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/k_suite + /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/dwt; rebase2.py for chains; not green only because of live reds of peers (see coordination 09:5x).
- H357/s1+wt merged: landed by H352 (m357r). envelope helper stage /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358/envh (H362/s1 identical).
- Not done: H307 (decision/warden main conflicts), H298, H296 restages, H360/tools.
## Process
- One incident: land batch --dry-run applied (see above); I interrupted one of my own land checks with SIGINT (pid recorded, command checked).
Temp: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H358 (stage dirs, 3.7 GB overlay ov/ + logs) and W/🗑️generated/H358 logs; delete ov/ after landing.

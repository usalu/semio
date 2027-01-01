# BIM outline acceptance and portable visual evidence

## Mounted outline checks

The shared Plan and Section acceptance previously credited focus on the document body or another window as a successful return to the drawing. It now verifies that the exact owning drawing surface has focus. A JSDOM fixture runs the serialized browser callback against the outline, body, neighboring drawing and other controls; language-neutral vectors and SQLite independently check the expected target.

The 70-row Section fixture exposed a second false failure. A new page could be visible while the previous command still marked the listbox busy, so the rehearsal could issue PageUp prematurely. Red run `20261231T194238453Z-35801-n28jj7` reproduced the failure in English and German. The rehearsal now waits for the expected page position and the end of its busy state. Run `20261231T194423334Z-61124-0lopqb` passed 15 tests and 60 assertions. This change is in acceptance only. It does not resolve the product race between requests on different anchors.

[The dispatch ordering audit](bim-outline-dispatch-order-audit-1231.md) found that a host dispatch can fulfill without confirmed settlement in the general program dispatch path. The exact applicability of that branch to paging and an authoritative publication-time outline epoch were not established. The controlled stale-page reproduction remains open, and r07 retains its current product behavior.

## Portable evidence

Visual manifests and verdicts now identify screenshots by canonical paths relative to their evidence root. The checklist resolves those paths for the reviewer. Fresh verification continues to bind every screenshot to its digest and authored scenario and rejects traversal and symlinks, including a symlinked root. See [the portability report](bim-visual-proof-portability-1944.md).

The final authored suite has 89 files and SHA-256 `5ca05d7d584af655434c2d31d73fd0ade43af43283086f4483fe88f3126a84f5`. Run `20261231T194610830Z-87013-j9nbr3` passed 38 tests and 156 assertions across browser-suite capture, visual coverage, promotion and the outlines. Run `20261231T194541791Z-79833-hfuo9x` passed 17 visual and review tests. The isolated installation succeeded in `20261231T194552093Z-82071-ro0s4t`. A combined run that overlapped the authored suite changes correctly rejected its stale proof digest. The stable-suite checks above are the verification results for the current files.

## Live release

The native resolver remains at 250 of 254 workspaces. Pixels-pattern Cargo update `20261231T193443042Z-26546-6i1uih` and r07 watcher `20261231T193445735Z-27010-ab9iv4` remain live. Read-only inspection found live shared-session grants and no verified obsolete ticket-owned grant to reclaim. No exact completed pattern result is available for reuse. The native stage, canonical candidate source, guarded native/WASM build, mounted acceptance and installation remain pending. No new build was written into the Pages checkout.

# Puzzle build continuation

The previous turn made concrete progress by repairing missing launcher imports and reaching graph-service startup. This turn checked the existing workspace again. The native source probe still fails before compilation on the locked `pin-project-lite` 0.2.19 crate. Both launcher entries link with zero Bun diagnostics.

## Dependency patch recovery

The actual Nx patch was the known corrupt transitional copy, SHA-256 `c78fe4489af8f33c6bed6023d7986d1615fd532815d5706fb6b65fde98c12fd9`. Its hunk at line 2047 announces seven lines but contains six. Git's read-only patch inspection refused it at line 2055. Atomically replaced only that verified stale copy with the exact archived content `3a6c53744fec5b91fa24110b85d9b4a3d0ef7c9fbf7d3edb599adc4547f97526`, which matches the previous fleet-head investigation. Git's patch inspection now finds all 41 file sections. No Git state or lockfile changed.

Restored the two English and German cache refusal entries used by the installer. Preflight and the landing lock gate now run the existing patch check, and landing rechecks include the patch files in the lock gate's inputs. The patch-integrity suite passes all seven cases with 36 assertions, including the independent Git parser. The caching catalogue schema and both language renderings pass. The separate key-usage test still reports the previously documented unused `reset.current-intent-changed` key.

## Native paths

The mounted publication handoff now checks cumulative receipt arithmetic before taking its resident Source outcome. Nightly rustfmt parsed the edited frontier. The funded handoff regression cannot execute until the locked crate resolves.

The focused launcher TypeScript project passes after aligning directory backend typing, lease fence and tempfail error definitions, and the funded staging promise capture. The fence, compiler retry, and bounded retirement tests passed 17 cases with 93 assertions.

The native image backend now follows its platform contract, which provides image reclamation on macOS and uses directory storage on Linux and Windows. The macOS escalation uses the mounted volume's exact device after rechecking the backing image, mount, and holders. The reclaim suite passed 40 cases with 155 assertions, including refusal when the mount table records another device. Two real-image cases were skipped on this host.

## Production acceptance

The authority-bearing `repo run --exclude-dependencies` dry run still requires the graph service. The default runtime directory is read-only here, the ticket-local socket path exceeds the Unix path limit, and the earlier default temporary graph socket could not listen. The fleet status probe saw no idle worker and could not reach the remote execution service. These are observations from this turn. No synthetic invocation or source grants were issued. See `authorized-dispatch-audit-2026-12-20.md`.

There is no current artifact with sufficient provenance for component publication or the installed editor journeys, and the browser has no usable listener or Chromium launch on this host.

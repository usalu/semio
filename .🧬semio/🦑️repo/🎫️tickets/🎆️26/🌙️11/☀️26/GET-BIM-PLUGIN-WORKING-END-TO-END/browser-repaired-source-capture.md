# Repaired BIM browser source capture

## Current browser input

The previously published browser package can only be used as evidence for source cut `62431105116afb795ae3f9ae8505d94aa1f80fa5642f8abc5895c78096bc45cb`. It lacks the current diagnostic, native identity and editor contract changes. The previous browser server and waiter exited, with zero smoke rows.

The browser capture now accepts an explicit input pin file. `bim-browser-repaired-source-pins.json` contains 19 exact live-source hashes for the BIM and Stdio contract, diagnostic and replication identities, value codec guard, editor and actor records, scene bridge, interaction vocabulary and plugin contracts. Run `20261210T023633942Z-90377-pvnu4z` verified every hash against the live tree. The capture checks the same pins again after its admitted checkout clone. The pin list covers the selected repaired files and does not replace the complete content-addressed checkout receipt.

Run `20261210T023644506Z-93414-inhe6u` is the new single-job capture-only operation. It requests the same 1,024 MiB used by the earlier successful full browser capture and has no compiler, dev server or Chromium child. A specific live PID and log check in `20261210T023758047Z-25252-q1t6au` showed that the capture, Stdio, native House and replication ID test were all still waiting for their reservations.

## Independent receipt check

`verify-bim-source-cut.py` opens the repository-declared receipt and streams its complete row file through an independent SHA-256 implementation. It verifies the workspace origin, root ID, file and link counts, and each required file's row and bytes. Positive run `20261210T023745716Z-19887-go54zm` verified the historical cut's 180,952 files, 319 links and four original pins. Negative run `20261210T023745731Z-19888-bt0dm8` refused that same historical cut under the current 19-pin contract at the expected Diagnostic TextSpan file. No current source cut, package or browser verdict is claimed yet.

On completion, independently verify and retain the new cut, then use the registered React prototype playground with the full source digest and normal host admission. A native cut uses a different capture selection. Package receipts and the nine browser phases remain separate acceptance gates. The active runtime shell should retain the server only when its browser consumer has a viable grant.

## Runtime fixture and capacity verification at 02:43 UTC

Watcher `20261210T023930705Z-65132-701pae` is live. It waits on this exact capture for up to 20 minutes. A successful capture with all 19 pins is independently checked before it starts a 180-minute managed source hold. It leaves the original capture untouched if it reaches its observation limit.

The current browser harness regression run `20261210T024129631Z-16594-8fy16i` failed two cases against a drifted fixture. The runner, its tests and the smoke script still matched their exact previously verified hashes. The selection fixture had lost the guard expectation from two gbXML rows and the three continuation-policy rows. Run `20261210T024235036Z-45098-kpm07l` reconstructed and restored the exact prior fixture hash `8ac0b49e05d2be44e7aae03ebda2a34466980b697ab78b88a97d4524123071ee`. The real bounded Bun rerun `20261210T024241297Z-48066-st5npu` passed 35 of 35 tests with 103 assertions. This covers the acceptance harness and guards, including independent SQLite checks, without launching a browser.

Current native CLI release `924a1c65…` and an available release `041257…` read the same unchanged capacity sidecars differently. Only release `041257…` returned both valid observed-tree identities and sample counts in the controlled check. The producer already supplies matching proofs. The current checked-in TypeScript reader deduplicated the observations while retaining independent reservations. The effect on an actual admission decision is unproven. Existing waits stay with their owning processes. See [the corrected ledger comparison](mcp-overlap-ledger-correction.md).

## Verified capture and queued publication at 02:48 UTC

Full capture `20261210T023644506Z-93414-inhe6u` finished 0. Watcher `20261210T023930705Z-65132-701pae` streamed and independently verified all receipt rows, 180,992 files, 319 links and the 19 selected file hashes. It now holds cut `328fd87cf92bd44e1139cbed4535b9b9a0863ec3e49f14ec131b3ad215749b9c` for 180 minutes in PID 92075. The browser launcher separately verified its same source and obtained an unused loopback port before requesting one 2,048 MiB grant in `20261210T024707669Z-95308-8frne4`. It uses the verified `041257…` repo generation that preserves the capacity sidecar fields in the controlled read. The new launcher is waiting for physical memory. Package compilation, served provenance and the nine browser phases are still open.

Native House `20261210T022716802Z-90474-uqbamk` reached component unit graph planning. Stdio compilation `20261210T022305722Z-87094-g4r2ip` remains in physical admission. The previously repaired replication ID library passed all 12 actual Rust tests. The registered Stdio worker now has the strict manifest selection on live source. Its focused Rust test `20261210T024807833Z-2642-s6d1wm` is queued; the old and current patch preimages and required subsequent launcher replay are in [the worker preflight](stdio-worker-current-preflight.md).

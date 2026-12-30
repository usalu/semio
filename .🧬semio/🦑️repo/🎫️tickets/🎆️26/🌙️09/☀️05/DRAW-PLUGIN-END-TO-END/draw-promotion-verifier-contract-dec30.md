# Draw Pages promotion verifier contract

The promotion watcher used an obsolete one-argument call to the production candidate verifier. The verifier takes the candidate directory and the source workspace. The old call would raise `TypeError` before the publisher dry run after successful browser acceptance. The production watcher now passes both paths.

The targeted regression reproduced the failure under `20261230T090440256Z-17917-wng226`. Four contract tests passed under `20261230T090649325Z-51704-5c79t4`. They cover the real verifier signature, waiting behavior, the exact version and manifest-digest pin, and promotion order and receipt with a temporary checkout. The tests mock publisher mutations and use the ticket's generated directory.

The original promotion process had already loaded the faulty source. Its exact Python child was stopped and its receipt `20261230T080725374Z-88669-066xc3` recorded exit 143. The replacement `20261230T090518332Z-86378-5e6e6k` was verified running and waiting on the original Chromium and WebKit acceptance receipt `20261230T080706567Z-57638-slfrxp`. The stage and both producers were preserved. The production verifier checks the current workspace against recorded native source rows and the Vite source witness before acceptance and again immediately before promotion.

The production candidate manifest was still absent at 09:06 UTC. The actual checkout held preview `7ab3157cb4d5c4a35cec3f868c097baeac0799fe54b4ff452a0ce70caad09c20`. No source provenance, browser acceptance, or Pages promotion success is claimed for a fresh release.

[Image buffer ownership audit](draw-picture-retirement-custody-dec30.md) and [keyboard tool-change proof](keyboard-tool-change-proof.md) track adjacent source follow-ups.

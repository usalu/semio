# Browser acceptance for a Draw update

The dirty-upgrade journey now requires a controlled second tab to decline the first save check. It verifies the first Draw page retains its navigation identity, its old release version and its existing layer count. It clicks the visible retry action, adds a new layer while a real IndexedDB transaction holds document writes, and checks that navigation waits for release of that transaction. The new Draw page must restore the resulting layer count.

After the loopback server switches to the candidate, the journey preflights the requested production version. It captures the actual new tab's boot manifest and entry responses during the upgrade. The browser entry must have the candidate manifest's exact URL, byte length and SHA-256 digest. The helper also rejects redirects. The manifest is verified before using its inventory to check the entry.

The loopback upgrade server now resolves the selected root on each request and returns complete responses to conditional requests. Two different fixture roots deliberately share the same manifest timestamp. Before the fix a conditional request after the switch received HTTP 304 instead of the new manifest. The test server sends `Cache-Control: no-store` so this experiment exercises the app's service worker and cache logic without the loopback server reusing HTTP cache entries by timestamp.

## Verification

- The gate simulation reproduced the missing first-refusal path in `20261230T032323944Z-64005-gq7osb`. The updated gate, preflight, boot identity and entry byte checks passed four focused Node tests in `20261230T032418125Z-93118-as5gr5`. The browser acceptance script passed a Node syntax check in `20261230T032418118Z-93117-87n5gb`.
- The real loopback server regression failed with 304 in `20261230T032509582Z-20894-83enfm` and passed in `20261230T032523500Z-28159-t5zgr3` with the exact candidate bytes and the gate document.
- The SVG oracle now catches the reproduced loss of geometry outside the export viewport while accepting an unchanged square under equivalent translation and scale. The fixture tests passed 2/2. [SVG acceptance analysis](draw-svg-visible-crop-audit-dec30.md)
- The stored recovery backup now admits one in-flight save, indicates progress and allows retry afterward. The mounted notice and storage suites passed 11/11. [Recovery backup verification](draw-backup-single-flight-dec30.md)

The browser journey itself requires the fresh production candidate. It has not yet been run against the changed harness. The fixture checks do not exercise Draw's live IndexedDB state across an upgrade or the browser's entry-response observation. The Pages output remains the older verified preview.

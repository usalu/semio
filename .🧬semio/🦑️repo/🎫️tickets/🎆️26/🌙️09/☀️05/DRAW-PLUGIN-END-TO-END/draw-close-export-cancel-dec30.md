# Interrupted close export

While the unsaved-close dialog exported a file, Stay, Retry, or unmount could dismiss or replace the operation without cancelling the active archive task. A later archive capture could then download after the person had moved on. Two presses in one React turn could also start two exports before the pending state rendered.

The dialog now admits one export synchronously, aborts its signal on Stay, Retry, Escape, owner change or unmount, and ignores late completion. The signal travels through both close-prompt variants to the actual archive-export task, whose existing cancellation checkpoints refuse download before delivery. A download already delivered cannot be recalled.

The mounted dialog regression initially failed three cases because two rapid presses launched two exports (20261230T043708706Z-54397-kn5a6l). The current mounted dialog cases, English/German close-dialog tests, and actual transfer-scope test passed 16/16 (20261230T043919961Z-48626-7o4gkn). The transfer test delays archive capture, aborts, resolves capture late, and checks that no download occurs. SQLite independently validates the language-neutral interruption expectation. No packaged native-app run was performed.

## Identity and supersede follow-up

Source inspection confirmed both close-prompt variants still forward the signal and the archive task removes its listener on completion. A mounted owner-switch case confirms that the former owner's export is aborted, its late completion cannot enable discard for the new owner, and a new export may complete normally. The combined close/export suite passed 17/17 (20261230T044123185Z-37157-p3gr1k).

The static-site library supersede path used the same dialog but discarded its export signal. Its port and actual export adapter now forward that signal. A source-wiring regression failed before that fix (20261230T044232878Z-87159-amt6y6); the mounted supersede dialog and source wiring suite passed 9/9 afterward (20261230T044259938Z-6951-1vy3xr). No packaged native or live browser claim.

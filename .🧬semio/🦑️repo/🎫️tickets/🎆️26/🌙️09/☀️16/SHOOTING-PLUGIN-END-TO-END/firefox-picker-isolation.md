# Firefox picker isolation

If the corrected single-click application harness still fails, run `repo tools exec --light bun -- <ticket>/firefox-picker-isolation.ts <absolute-Forest-GLB-path>`. It uses the existing stock Firefox BiDi owner and an independent local page to compare one detached and one hidden attached native file input. It reports native cancel/change order, connection state and timestamps, then independently hashes the selected `File.arrayBuffer()` bytes. Both cases are attempted even if the first fails.

Bun bundled the probe and its existing helper successfully (`20261229T121857276Z-45391-oyveo2`). No browser was started for this change. A successful isolated case does not prove the application's chooser or downstream import succeeds; compare the application passive trace before changing its picker.

# Held controls keep their original action target

The BlockList palette reuses its button elements when the selected step changes. A queued click, Enter, or Space could therefore add a block to the newly selected step when the original command settled. The restored neutral delivery vectors reproduced all three incorrect replays (`20261228T084125734Z-27351-9p8au3`). The shell now retains the original control action and focus attributes alongside existing owner checks. A held press keeps its target or is dropped through the normal notice path.

The BlockList and both Layout suites passed 36 tests in `20261228T084319288Z-31849-i4qx1f`. They include unchanged-target delivery and switched-target refusal for each input, plus real Chromium checks for mobile and desktop canvas coverage, docked window hit targets and touch sizes. The ticket config now discovers the repository-owned Chromium instead of using the empty desktop Playwright cache.

R51 recorded a fresh 211,856-file planning capture, digest prefix `01b4a7976d84`. It passed the command import validation with 5,265 files and has entered the graph memo stage. The release runs its later tasks on the live tree. This renderer test pass still applies to source and isolated Chromium fixtures, before candidate acceptance.

# World context menu request ordering

The shared World3dHost used by Puzzle 3D and 5D already rejects earlier replies using a request epoch. It did not clear a visible menu when a subsequent right-click requested actions for a changed selection. The mounted React host regression reproduced `First action` remaining visible after the second request began. The host now clears the current menu when starting the replacement request; the epoch continues to reject late replies.

The existing World3dHost component harness mounts the real host in jsdom with the WebGL boundary mocked. Its new test changes the selection, opens a menu, starts another request, checks the old action disappears, and checks reverse-order replies retain the newest menu. The native renderer Vitest configuration ran the focused test: red before the change at the old-action assertion, then green (1 passed, 24 skipped) after it, including reverse-order replies.

The official `repo test-file` run `20261220T071126793Z-2-t8qp6z` was cancelled during its initial source-lane clone before a test executed; the focused owner Vitest fallback in `🗑️generated/dec20-board-context-check.sh` supplied the red and green runs. This does not claim a browser or compiled guest journey.

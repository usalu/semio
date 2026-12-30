# Plan waypoint focus and pointer capture

Removing a selected waypoint moves keyboard focus to the next surviving waypoint or the previous one when removing the final point in a sequence. When no waypoint remains, focus returns to the selected placement. The context menu and Delete key use the same path update. Shift+F10 continues to open the context menu. Losing pointer capture discards the preview and leaves the stored route untouched.

The keyboard focus regression failed against the earlier staged package. The live implementation passed in Chromium at 320 CSS pixels and WebKit at 1,440 CSS pixels. Both runs exercised context removal, focus with selection on the remaining point, real pointer movement followed by explicit capture loss, no change to the shared address, and Delete with focus return to the placement. The 11 focused Playground drag tests also passed.

WebKit desktop also confirmed the visible hover background using computed style. Both browser probes passed again against the staged Pages package.

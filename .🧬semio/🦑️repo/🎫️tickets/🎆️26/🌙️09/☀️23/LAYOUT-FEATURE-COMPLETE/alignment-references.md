# Alignment references

The command palette offers Automatic, Selection, Page and Page Margins in English and German. The selected-frame context menu offers each edge and centre under Align to Page and Align to Margins. Automatic retains the existing selection-size rule.

Alignment uses each owning page’s coordinates and the visual bounds of rotated frames. It moves the frames of a group together and uses the existing retained mutation batch for undo. A page with crossed or collapsed margins produces a localized diagnostic before any mutations are returned.

The editor-command fixture covers page trim alignment, asymmetric margins, locked frames, rotated frames, a selected single frame, and crossed margins. Its independent three.js oracle agreed with all 31 cases. A command record round trip exercises the margin target, and the context-menu test checks that both submenus supply the correct target arguments.

The native test was submitted through `repo test-rust`. Local capacity kept the test queued and the fleet status command could not read a mounted fleet store. I cancelled the queued test to leave capacity for the release build. The capacity issue is tracked as `g1-m17-431`. The source limits check also reports that the existing Layout editor and editor-command test units exceed the default aggregate limits.

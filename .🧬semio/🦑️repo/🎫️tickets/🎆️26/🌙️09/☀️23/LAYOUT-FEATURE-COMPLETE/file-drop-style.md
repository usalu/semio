# File drop stylesheet

The imported natural-file-drop stylesheet was absent in live source, not omitted by the graph capture. Added the stylesheet with an outline on marked targets. A jsdom test checks computed styling for window and canvas targets; it failed for the missing file before the change and passed afterwards. The full graph was not run.

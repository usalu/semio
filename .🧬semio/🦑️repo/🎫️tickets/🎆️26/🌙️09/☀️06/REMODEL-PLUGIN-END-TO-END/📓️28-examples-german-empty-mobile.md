# Shared Examples German mobile check

The shared authored NavbarExampleSelect, compiled with the authored stylesheet, was mounted at 320×640 in managed Chromium and WebKit. New German touch cases selected the localized empty option, reopened it with the visible selected indicator, and selected a longer localized option while its row remained inside the viewport. The existing English keyboard selection, Escape focus restoration, replacement-gate race and touch selection cases also ran. All six browser cases passed in run `20261228T175704746Z-98789-5m3q4k`.

This is an isolated shared-component fixture with controlled example data, not a native Remodel candidate or a full shell journey. No new product issue was established and no production source changed in this check.

The pending-picture focused suite passed all four cases in run `20261228T175523854Z-95138-pkqfh3`; the picture-root strict TypeScript scope passed in run `20261228T175456915Z-93836-cobqg8` after the current caller was restored.

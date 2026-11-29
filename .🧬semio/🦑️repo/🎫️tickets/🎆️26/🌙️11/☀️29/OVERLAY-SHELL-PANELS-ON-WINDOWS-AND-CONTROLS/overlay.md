# Panel overlays

Opening or resizing an anchored panel leaves windows and control positions unchanged. Window action and measure panes also overlay content. On mobile the canvas keeps its layout and becomes inert under the open panel.

The focused Vitest suite passed 17 tests in jsdom, including all eight panel anchors and both mobile canvas modes. The plain repo test-file runner lacked a DOM. The running drawing UI was not visually verified.

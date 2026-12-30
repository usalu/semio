# Scroll target export

ContextMenu, PanelTabBar and Command import `revealScrollTarget`, but Scrollable exported only `revealScrollFocus`. The missing export was reproduced by the focused suite (`20261228T200150574Z-79280-hrl8yv`). Restored explicit descendant reveal by sharing the existing focus geometry, overflow, RTL and sticky scroll-padding behavior; non-descendants are ignored and no focus or ancestor scroll is changed. The focus helper now delegates to the same implementation.

The Scrollable JSDOM suite passed five cases and 23 assertions (`20261228T200209223Z-80001-fvmcy2`), including explicit non-focused target, sticky clearance, containment and existing focus behavior. A fresh Play/Vite build and actual browser receipt remain necessary.

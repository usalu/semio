# Shared panel keyboard focus and tab reveal

A keyboard open on the folded panel tab now treats the same tab still
focused in the owning panel as the opening focus. It moves to a real body
control, while a pointer activation or a subsequent explicit move outside
preserves the current focus. Chrome-hosted and panel-hosted tests cover all
three cases. The stale tab-strip calls now use the existing explicit-target
scroll helper for layout and resize. A controlled offscreen tab advances by
95 pixels in its viewport without taking focus. The combined Panel and
PanelTabBar component run passed 24/24.

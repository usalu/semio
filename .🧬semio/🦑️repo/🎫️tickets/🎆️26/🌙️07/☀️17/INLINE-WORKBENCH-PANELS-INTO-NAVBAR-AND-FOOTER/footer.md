# Footer panel toggles

The shell now places the bottom-left, center and right panel toggles inside the footer. Opening a panel keeps its header in the footer band. Tablet toggles retain compact labels, and mobile continues to use its dedicated panel switcher.

All three regression cases failed before the change and passed afterward. They check footer item placement and the open-panel offset. The running drawing UI was not visually verified.

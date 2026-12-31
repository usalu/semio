# Domain layout audit

Inspected the terrain measure panel and its actual World3d HUD host, the map control bars, and the split diff view. The terrain HUD deliberately switches its scrolling owner at short viewport heights and the measure panel is inside that bounded HUD; the map control bars use the scrolling shared-border row; the diff view reserves its single divider explicitly. These observations alone do not establish another defect, so no product change or browser validation was claimed in this slice.

# Authored hidden matte retention

Normal scene preparation previously discarded the mask scope whenever its designated child was hidden. That made the group's siblings visible even though the designated matte contributed no coverage. The red vector-preparation regression 20261230T173639638Z-79697-du356s found no group#mask for an implicit hidden alpha source.

Both preparation twins now choose an existing designated child regardless of visibility, preserving an empty matte scope when it is hidden. Missing explicit sources and empty groups remain unselected. Clip mode still converts the matte to opaque geometry while preserving its visibility.

The shared fixture covers implicit and explicit hidden sources, alpha zero and visible alpha, hidden luminance, hidden clip and zero-opacity clip. Real DocumentVectorJob output is rasterised and compared with an independent Sharp SVG at work grants 1, 7 and 4096. The complete TypeScript preparation suite passed 120 tests and 1,674,388 assertions in 20261230T173727172Z-4798-4f0yay. A native test uses the same fixture and checks prepared selection bounds but has not run due to host capacity.

# Transform preview resources

The Paint2d transform overlay imported a missing resource owner. The restored owner deduplicates concurrent loads by key, closes decoded bitmaps, clears lifted canvases, releases both if disposal happens during asynchronous loading or lifting, preserves remainder bytes while live, and permits retries after failed loads. The overlay supplies its existing abort controller and owns one resource set per effect lifetime.

Focused Bun tests passed four lifecycle cases in run 20261228T070830251Z-68334-64def6. The prior focused run confirmed the missing import. No Vite release or native compiler ran in this work.

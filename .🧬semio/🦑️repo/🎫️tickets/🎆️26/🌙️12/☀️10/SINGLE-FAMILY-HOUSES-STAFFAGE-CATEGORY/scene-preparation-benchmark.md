# House scene preparation timings

The probe called the shared production house-scene preparation function against all eight authored assets, with their local climate normals. After two warm-up calls per asset it measured eight distinct days in July and eight in January. The winter calls used an explicit 0.12 m snow depth. Each call created a contextual asset distinct from the original.

Across 128 samples, the site-and-season medians ranged from 0.32 to 1.36 ms and the slowest sample was 2.46 ms. This measures synchronous scene preparation on this host. It does not include cold asset download, lazy mesh decoding, worker upload, frame rendering or browser interaction latency. The sample did not justify adding a new context cache before the browser check.

Run `20261230T085937254Z-51721-0et1k7` exited 0. The input is [scene-preparation-benchmark.ts](scene-preparation-benchmark.ts).

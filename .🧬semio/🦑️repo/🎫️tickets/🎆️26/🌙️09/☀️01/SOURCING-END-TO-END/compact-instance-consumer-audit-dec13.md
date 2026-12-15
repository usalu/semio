# Compact Instance Consumer Audit

The schema-owned in-flight layout moves instances to `<cut Products>/i/prototype/<owner>/<variant>` with `m` and `e` children. Reprojecting all actual aa8a installed module and extension entries (195 and 132) yields a maximum 240 UTF-16 units and 244 UTF-8 bytes for each, leaving 12 bytes below 256 on this host. This is a census of those actual retained filenames, not a universal bound for other roots or future outputs.

The serve owner, Vite instance host, watcher, source keeper, functional binding and supervised launcher use `serveInstanceLayoutV1`, `listServeInstancesV1` or their provided layout fields. Their shared source `browser/prototype/modules` and `runtime/extensions` are distinct paths and should not be renamed. The unit `layout-verify` and `compact-stage` fixtures deliberately construct arbitrary layout fields; literal directory names in those fixtures do not by themselves imply production dependence. An old ticket-only benchmark hardcodes an old private source path, and the fleet worker-disk synthetic fixture includes an old sample path; neither was established as a live activation consumer.

No production edit, build or storage mutation was performed in this audit. Actual placement and readiness remain to be verified by the owned React lifecycle.

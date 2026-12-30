# Catalog test isolation

The first-load metadata check now reads authored Procedural/Flow descriptors, component Cargo dependency metadata and Flow extension operator manifests. The graph oracle and actual site manifest remain checked against the authored example cases, without relying on generated catalog completeness. The strict unavailable-root test uses the real runtime through registered light Bun, avoiding Vitest Node loader incompatibility with Bun-specific repo tooling.

Receipts: complete catalog Vitest suite 8/8 `20261227T073038632Z-90812-j6kx6d`; native Bun strict-root check `20261227T073019238Z-88046-1i1a2f`; focused first-load check `20261227T072957679Z-85508-1uny0k`. Earlier first-load attempts `20261227T072927026Z-81557-7kuw52` and `20261227T072942719Z-83914-c3iez7` failed on non-component directory discovery; filtering authored component directories fixed them. No native build was started.

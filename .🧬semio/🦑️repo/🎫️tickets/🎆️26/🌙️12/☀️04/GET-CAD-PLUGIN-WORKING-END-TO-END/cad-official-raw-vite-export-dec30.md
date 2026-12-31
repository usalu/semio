# CAD official Vite site raw export

The closed raw receipt schema now admits the pairs `bim / os-dev:bim:react` and `cad / os-dev:local-site:cad:react`. Both the root Original issuer and `repo dev browser-pack` read the same schema declaration. The native handler requires that the Original match every argument and opens the managed Vite output for the selected release owner.

After the official CAD local site build prints its managed output, export that path into a fresh private destination inside this workspace.

```sh
repo dev browser-pack cad "<managed CAD site output>" "<new private destination>" --raw
```

The expected managed output is under `products/vite/release/50ff74a22a63807c/out` within the mounted build cache. The candidate contains only the declared files and keeps their Vite layout. The sibling `<new private destination>.json` records the owner, source, destination, sorted paths, byte counts, and SHA-256 digests. The exporter writes it after the held reader completes its final recheck. The candidate and receipt each require an unused destination.

The owner tests cover exact CAD and BIM routing, mode and argument substitutions, destination overlap and traversal, CAD ordinary and local-bundle owner refusals, cross-product reader refusals, receipt schema, declared file selection, checksums, and cleanup. Ajv independently validates the closed receipt pairs, and the root mode fixture runs against a SQLite oracle. The green focused run passed 19 tests and 247 assertions across nine files (`20261230T163648612Z-25271-ih2prp`). No official site build or publication was run in this task.

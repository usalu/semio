# Hub XLSX and Sourcing Cargo Wiring — 13 December

The first ordinary Hub metadata failure was a missing inherited `semio-s-artifact-stdio-xlsx-base-number-format` workspace dependency. This was not an obsolete package: its existing number-format crate manifest and source are present, the XLSX base editor reexports the crate's public number-format functions, and existing tests use the OpenPyXL fixture. The XLSX owner workspace now lists that exact crate as a member and maps the same package name to its actual path in `workspace.dependencies`. No package source, XLSX law, or other package requirement was removed.

The independent ticket oracle `hub-xlsx-workspace-wiring-oracle-dec13.py` reads the real manifests with Python `tomllib`, checks exact owner/consumer and source export, and uses SQLite for unique membership. Before the edit it refused with `('number-format', 0, None)` (run `20261213T074849097Z-93135-yfqowd`); after the edit it passed (run `20261213T074921672Z-93969-7dpvnt`). The actual offline locked no-deps Hub metadata separately reproduced the missing inherited dependency (run `20261213T074854739Z-93286-l2nw8h`, exit 101) and then advanced past it.

The next actual metadata failure was contradictory workspace ownership for Sourcing. All four existing packages—`semio-hub-sourcing`, its editor and viewer apps, and `semio-hub-sourcing-component`—explicitly name their already-authored `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml` workspace. The outer `🌎️hub/Cargo.toml` redundantly listed all four as its own members. It now excludes the nested workspace and no longer claims those four members; its existing path dependencies for the editor and viewer are unchanged. The repository's authored owner-manifest discovery covers the nested root. The independent `hub-sourcing-workspace-boundary-oracle-dec13.py` reads TOML, checks all four actual package owners with SQLite, preserves those outer dependencies, and checks the actual generated plugin registry and trusted bootstrap selection for the Sourcing component. It was red before the edit (run `20261213T075045386Z-96105-26cxx5`) and green after it (run `20261213T075059570Z-96449-ccfbg8`).

After both fixes the exact offline locked `--no-deps` Hub metadata query succeeded (run `20261213T075105354Z-96594-83ivf6`, exit 0). The corresponding selected nested Sourcing workspace query succeeded (run `20261213T075117055Z-96928-6dsngi`, exit 0); Cargo reported the nested root and exactly those four members. These are manifest/ownership results, not a compilation or full dependency resolution.

One further explicitly requested, offline locked full-resolution metadata probe was admitted as a 512 MB tool query and failed (run `20261213T075145117Z-97793-l5es6x`, exit 101) on the real absent `semio-s-artifact-stdio-xlsx-base-workbook-formulas` manifest. Cargo's reported dependency chain is `semio-hub-stdio-component → semio-hub-stdio → semio-s-artifact-stdio-xlsx-base → semio-s-artifact-stdio-xlsx-base-reference-work → semio-s-artifact-stdio-xlsx-base-workbook-formulas`. This proves that missing owner is reached by the real full resolved graph, beyond a mere unused workspace declaration. Its implementation and range-cache semantics were not modified.

Copyable checks from the checkout root:

```sh
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/hub-xlsx-workspace-wiring-oracle-dec13.py'
repo tools exec --light python -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️01/SOURCING-END-TO-END/hub-sourcing-workspace-boundary-oracle-dec13.py'
repo cargo --store=shared --configuration=release -- metadata --offline --locked --no-deps --format-version 1 --manifest-path '🌎️hub/Cargo.toml'
repo cargo --store=shared --configuration=release -- metadata --offline --locked --no-deps --format-version 1 --manifest-path '🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml'
repo cargo --store=shared --configuration=release -- metadata --offline --locked --format-version 1 --manifest-path '🌎️hub/Cargo.toml'
```

Only `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml` and `🌎️hub/Cargo.toml` changed in production. No lockfile or implementation was changed, and no compiler build or live Hub was started.

# Space Boot Cargo Closure Audit

Read-only source and current launch log audit; no build or process changes. The log shows `playground:components`, one component build, and at line 3963 admission of `semio_s_artifact_stdio_txt_tests` (predicted 2210 MB). The unit name is not evidence that Cargo is running a test.

The manifest and Hub lockfile give a normal dependency chain:

1. `🌎️hub/🧩️compositions/🪐️space/🧩️component/📦️packages/🦀️rust/Cargo.toml:56`: `semio-hub-space-component` depends on `semio-hub-space`.
2. `🌎️hub/🧩️compositions/🪐️space/📦️packages/🦀️rust/Cargo.toml:21`: `semio-hub-space` depends on `semio-s-artifact-space-home`.
3. `✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/📦️packages/🦀️rust/Cargo.toml:18,50`: Home lists `semio-s-artifact-stdio-txt` under ordinary dependencies, along with csv/json/xlsx/zip.
4. `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🔤️txt/📦️packages/🦀️rust/Cargo.toml:17,23`: txt lists `semio-s-artifact-stdio-txt-tests` under ordinary dependencies, not dev-dependencies.

Despite its name and location beneath `🧪️tests/🔬️unit`, the latter is a library carve with real runtime exports: its `📦️packages/🦀️rust/🦀️.rs` defines `TxtApps` and exports artifact definitions, codecs, editor and viewer. The txt root `🦀️.rs:13-35,112,133` publicly reexports those items. Removing it or moving this edge to dev-dependencies would break the existing runtime assembly. It is not a stale Cargo test selection merely because the package is named tests.

Startup selects missing boot components through `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🛠️dev/🎮️playground/🟦️.ts:152-185`; this log reports one component, not evidence that the whole workspace was built. Home declares txt as an import/export carrier (`✏️s/🔌️plugins/🪐️space/🗿️artifacts/🏠️home/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🦀️.rs` and its txt serializers). The actual need for the full txt app at boot, as opposed to a narrow format/codec contract, remains to be established.

A safe long-term closure reduction requires separating production items from the misleading tests carve, isolating the minimal txt carrier/schema interfaces used by Home's import/export, and auditing/removing unused ordinary edges across Home and its schema, operations, editor, inferences, example and viewer carve manifests (all currently name txt). Preserve import/export behavior and validate the resulting production unit closure and language-agnostic behavior; removing one Home root edge alone cannot prove txt disappears because of those parallel paths. No currently supported flag to remove this transitive Cargo dependency from the already-running boot was established.

# CAD Pages nested release root

## Evidence and route

Compared the raw rc5 candidate at `/Users/ueli/.sbc/rc5-raw` against the ticket's verified Pages baseline receipt (`3c5f0a81d422`). Exactly six `cad-assets` files changed, all under `cad-assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/`: `↔️offsetCurve.json`, `✏️trim.json`, `🌸️arrayPolar.json`, `🎈️solidOffset.json`, `🏺️revolve.json`, and `📐️draft.json`. The differences are authored behavior/text changes: trim adds solid acceptance; arrayPolar/revolve/draft wrap angle reads in radians; offsetCurve and solidOffset prompt strings changed. The raw candidate still needs these bytes while old root files must remain stable.

The CAD wasm has literal `/cad-assets/🏠️house-plan/🖼️.png` and `/cad-assets/🌲️concrete-forest-reference/🖼️.png` references. A policy that moves the whole `cad-assets` tree would break those. The packer now supports schema-backed nested `releaseRoots` inside a `stableRoots` entry. CAD keeps `cad-assets` stable and versions `cad-assets/🏗️modelDefinitions` at `/r/<release>/cad-assets/🏗️modelDefinitions`. It rewrites full nested asset URLs, moves only the physical nested subtree, and leaves other `cad-assets` paths at their original URLs. Logical split-file paths also participate in routing even when no raw file remains in the output tree. The publisher's existing stable-root and release retention logic then verifies unchanged root assets while keeping the deployed and new release closures.

## Source changes

- `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🚚️distribution/🌐️static-site/🧬️schema/🔣️.json`: optional, path-validated `releaseRoots` schema property.
- `.../static-site/🎛️sites/🔣️.json`: CAD release policy declares `cad-assets/🏗️modelDefinitions` nested under stable `cad-assets`.
- `.../static-site/📦️pack/🏷️release/🟦️.ts`: nested route classification, validation, full-path reference rewriting, and subtree placement.
- `.../static-site/🟦️.ts`: required-file admission resolves declared nested release-root paths under the candidate release ID.
- `.../static-site/📦️pack/🧪️tests/🟦️.ts`: two-version fixture asserts the changed subtree gets a new immutable URL, stable image stays at root, and publish receipts retain both old deployed and new closures.
- `.../static-site/📦️pack/🧪️tests/🟦️.ts`: the pre-existing split-core test also asserts top-level manifest-only file paths are rewritten; a new fixture asserts a nested logical split path is routed with its parts even when the nested raw subtree does not exist.
- `.../static-site/🧪️tests/cad-pages.test.ts` and `.../static-site/🧪️tests/🧫️fixtures/cad-pages.json`: schema checks cover legal and invalid nested-root values.

## Validation state

No Pages directory, candidate, pack output, browser, or build was changed or run for this investigation. Repo Python run `20261226T220624473Z-391-dvs0n9` parsed the policy schema and fixture, checked all invalid release-root fixture strings against the schema pattern, and independently confirmed the CAD model-definition path is nested while the forest reference stays stable. The static-site regression sources were added while the production/browser run owned execution capacity; the targeted test still needs a repository test run before this routing change is considered validated.

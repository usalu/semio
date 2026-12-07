# Dependency generations bound one checkout's workspace packages into another

## Root cause
- Bun writes absolute workspace links (`node_modules/@semio-tech/<pkg>` -> `<root>/<path>`) into a generation under `.cache/b/d/m/j/<id>/`. The generation id was a content key that did not name the root those links point into, so a `--source=snapshot` sync inside `~/.l/3f08/s/repo-6` and the live tree reached the same id, and the live tree adopted links into the snapshot.

## Design (landed in the tree at 11:41 by a concurrent change, verified here)
- `javascriptDependencyContentKeyV1` (`bootstrap/📦️dependencies/💾️storage/🟦️.ts`) hashes the canonical absolute `linkRoot` with recipe, toolchain, platform, scope, members and every workspace-relative input byte; `inspectJavascriptDependencyInputsReadV1` passes `resolve(workspace)`. Two roots never share a generation; one root always reaches the same one. The Go launcher classifier is unchanged: it only inspects the neutral consumer links, which stay root-independent.
- `javascriptDependencyWorkspaceLinksConfinedV1` states the invariant (every workspace link of a generation lies under its link root).
- Existing generations keep their old ids and are collected naturally; new syncs produce root-qualified ids. Nothing was rewritten by hand.

## Law
- `💾️storage/🧪️tests/🗝️content-key/` (language-agnostic `🔣️.json`, TS law `🟦️.ts`, independent Python oracle `🐍️.py`): the key equals the oracle, differs between live and lane roots and between modes, and the confinement predicate matches the oracle on foreign-root rows. Run: `repo test-file` on `🟦️.ts`: 3 pass.

## Verification
- `repo test-file` content-key law: 3 pass, 0 fail. Live `repo tools exec --light bun -- --version`: 1.4.2.
- Not run: `repo dependencies sync --all` (not needed, no scratch sync); the stdio-pdf build was not touched.

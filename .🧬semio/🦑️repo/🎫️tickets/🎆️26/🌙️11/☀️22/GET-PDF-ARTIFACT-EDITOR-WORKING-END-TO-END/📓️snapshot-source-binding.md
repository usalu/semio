# Snapshot runs: "exact managed workspace Source binding required"

## Root cause
- The message comes from the Go launcher classifier `ClassifyWorkspaceNamespace` (`🚀️launcher/📦️packages/🐹️go/📦️workspace-namespace/🐹️.go`). Every Nx runner child (`repo "$SEMIO_NX_COMMAND_RUNNER" <digest>`) starts through the installed launcher and classifies the root it runs in. The en/de text catalog entry is in `📚️library/🏗️build/🚉️land/🔣️.json` (`workspaceBound`).
- In a snapshot root (`~/.l/3f08/s/repo-N`) `.cache/b/d/m` is a link to the live store. The dependency owner first finds `node_modules` there as a directory ("kind":"directory" mismatch, the "stale receipt ... binding-changed" restart), then relinks it to the neutral generation (`.cache/b/d/m/j/bd2fe...`). That generation's ready receipt carries root-independent Source links under `<store>/consumer/neutral/node_modules`.
- The classifier required `binding.Source == <root>/node_modules`, so a snapshot link to a neutral generation never matched (`matches != 1`). Reproduced: with `node_modules` linked to `bd2fe...` in `repo-4`, `repo <script>` died with the exact message.
- The working tree already accepts the neutral Source spelled as the root's store path or as its physical path (uncommitted diff of `workspace-namespace/🐹️.go`, `consumerSchema` in the launcher workspaces schema). The installed launcher `~/.local/bin/versions/9feb4b48048910db/repo` (built Nov 30) predates that change, so the runner children still run the old rule.

## Change in this ticket
- Regression rows for a root whose store is a link to a physical store (the snapshot layout): `neutral-linked-store` (accepted) and `neutral-linked-store-foreign` (refused). Language-agnostic fixture `🚀️launcher/📦️workspaces/🧫️fixtures/🏷️managed.json`, schema enum in `📦️workspaces/🧬️schema/🔣️.json`, Go law `🧪️tests/🏷️managed-workspaces/🐹️.go`, TS oracle `🧪️tests/🏷️managed-workspaces/🟦️.ts`.

## Verification
- Go: `TestWorkspaceManaged` (15 rows) and `TestWorkspaceDetached*` pass with the canonical overlay (`go-overlay-test.ts` writes it; `go test -overlay ... -run TestWorkspaceManaged .` in the Go module). `repo run @semio-tech/repo-launcher-go:test` could not be used (see below).
- TS: `repo test-file --lang=en -- <managed-workspaces/🟦️.ts>` passes (4 tests).
- Not verified end to end: the installed launcher must be rebuilt and installed (a launcher install while the long build runs would change every runner child; do it after the build).

## Other failures seen in snapshot runs (separate tickets)
- `repo run @semio-tech/assets:build --configuration=prototype --source=snapshot`: "Live Original resource control issuance required" (resident service, mixed `repo-6`/`repo-4` paths in the stack).
- `repo run @semio-tech/repo-launcher-go:test` in a snapshot: "Closed authorizer relative source path required: ../../.l/3f08/s/repo-6/..." (snapshot root outside the workspace).
- Launcher in `repo-4`: "workspace package destination names another source: .../node_modules/@semio-t..." when `node_modules` is the materialized directory.

## Update
Live repo broke when node_modules was relinked to the neutral generation; the stale installed launcher rejected it. Rebuilt the Go launcher from the working tree and swapped ~/.local/bin/repo to ~/.local/bin/versions/neutral-*/repo; live `repo tools exec --light bun -- --version` prints 1.4.2 again.

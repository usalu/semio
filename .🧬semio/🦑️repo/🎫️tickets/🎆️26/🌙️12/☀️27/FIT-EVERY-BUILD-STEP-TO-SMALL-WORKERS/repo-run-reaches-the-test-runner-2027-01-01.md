# `repo run` is refused since the gate landing of 31 December, 21:59

- **Seen:** hub, 03:32 to 03:40, `repo run @semio-tech/fixture-generator-stdio-bmp-v3-any:🏭️generator --dry-run`: plan answered, then exit 1, "Concrete captured workspace path required: …/vitest/dist/config.js". Blocker g1-server-4206.
- **Cause:** `🧩️change-group/🔌️adapters` → `🚦️gate/🛰️fleet` (new) → `🛰️fleet-run` → `🚉️land/🛰️remote` → `🚉️land/🔬️gates` → `🔬️test-file/⌨️command` → `🧪️vitest` → `vitest/config`. The gate needs only `parseTypecheckTailV1`. change-sets writes the cure.
- **Strict captures in operation (read):** the Nx tools on every command through Nx (`🛠️tools/🟦️.ts:154-157`, `🚀️bootstrap/📜️script.ts:408`) and the compiler code of Rust tasks in `run`, `run-many`, `affected`. Sealing, promoting and the build's own code allow installed packages and are not hit.
- **Check:** `capture-reaches-no-test-runner.ts [<entry>...]`, 7 to 34 s per entry on the loaded hub. Eight entries refused on live (five of the graph side, three strict ones). It has not yet come out clean anywhere; that must be seen once on the cure.
- **Readiness:** `repo-mcp` (`repo run repo-mcp:install`) would fail at its next run, by the code.

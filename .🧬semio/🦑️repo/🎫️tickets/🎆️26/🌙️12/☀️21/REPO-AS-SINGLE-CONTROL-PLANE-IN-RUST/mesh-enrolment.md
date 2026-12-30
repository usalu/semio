# When a machine enrols in the fleet mesh

`semio_framework_repo_cli_mesh_ensure::ensure` has one caller: the CLI entry (`⌨️cli/🚪️entrypoint/🦀️.rs`).

Skips it: `help`, `version`, and every native read, that is a route whose declared `effect` in `⚙️operations/🔣️catalog.json` is `query` and that a native handler answers (`NativeBuildRoute::is_native_read`). A new read declared that way skips it without any list to edit. Cases: `⌨️cli/🧪️tests/🧫️fixtures/🚪️entrypoint/query-route.json` (`nativeRead`).

Still runs it:
- every command (`effect: command`), such as `run`, `claim add`, `land`, `fleet mesh`;
- a read the native handlers decline and TypeScript answers (`tools verify` today, `show`, `graph` where no handler answers);
- `repo mcp` (every agent session starts one) and `repo dashboard`.

So on a machine where someone only types native reads, nothing enrols it until the first write, agent session or dashboard. The reads do not need the mesh: they read the fleet store directly.

DE: Lesende Befehle mit nativer Antwort melden die Maschine nicht am Flottennetz an; schreibende Befehle, noch nicht native Lesebefehle, `repo mcp` und `repo dashboard` tun es.

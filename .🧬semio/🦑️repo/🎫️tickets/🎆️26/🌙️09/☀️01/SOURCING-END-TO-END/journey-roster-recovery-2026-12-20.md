# Journey Roster Recovery — 20 December

Suite-bound verdict validation now requires the exact ordered English and German roster and rejects missing, duplicated, reordered or unknown suite rows. Collaboration selects the authored local, Hub, relay and Hub-only rows according to the same environment conditions as the journey, including refusal of incomplete Hub-only configuration. Generic suite-less bilingual verification remains supported. The command-line verdict mode now forwards the requested suite. The independent Python fixture oracle uses `SEMIO_REPO_BINARY` when provided.

Focused Bun run `20261220T013346804Z-97551-2prg19` passed 10 tests / 51 expectations across roster, functional binding and History admission; the binding fixture also completed its Python oracle. No browser or managed live acceptance was run.

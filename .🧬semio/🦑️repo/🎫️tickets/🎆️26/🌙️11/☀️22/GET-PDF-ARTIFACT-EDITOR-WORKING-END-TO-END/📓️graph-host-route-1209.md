# Graph host route — 2026-12-09

Read-only inspection of the current `repo run --help` and `repo service host --help` found no supported in-process or disconnected graph option for a task run. The service help states that `run`, `run-many`, `exec`, `affected` and `watch` start the per-user graph service on demand and never load its fact index themselves. `--source=snapshot|live` controls task source, `--snapshot` selects an earlier retained cut, and `--exclude-dependencies` narrows admitted owners; none disables the graph host. `--workers=off` controls task workers. `SEMIO_GRAPH_SERVER=off` disables sidecar startup and is not an in-process task-graph route.

No additional serve attempt or shared service mutation was made. This finding does not prove that the service could not recover through its supported start/status lifecycle.

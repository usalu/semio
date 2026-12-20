# CAD Runtime Audit

The CAD editor has host-shaped tests in `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/⏪️history-and-convergence/🦀️.rs`. They exercise object creation, rendering, a single persisted history row, undo, redo, and gesture convergence. Their presence does not establish that they pass.

`repo show projects` failed because no serving copy of a sealed graph was published. Blocker `g1-m16-393` was reported. `repo test-file` for the convergence test remained pending for more than three minutes without a verdict while shared repository infrastructure was building. No runtime source was changed without an observed failure.

The `repo test-file` request timed out after 300 seconds. A direct supported targeted run, `repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-cad-cad-editor --test cad_editor_history_convergence`, progressed through source generation but could not acquire a lane: the host volume had insufficient free space for its image. It was cancelled without a verdict. Capacity blocker `g1-m16-396` records this failure.

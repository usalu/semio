# Editor animation command test boundary

The four animation command tests now compile as the `animation-commands` integration target. They call the existing public command planner, use the same language-neutral fixtures, and retain the independent glTF reader checks. The production library no longer includes this test-only source; no public production API was added.

Cargo metadata accepted the workspace and manifest. `repo limits --json` measured the remaining editor host lib-test peak at 971,106 source bytes, 108 sources and 11,142 active lines, still above the 262,144-byte, 32-source and 4,000-line caps. The integration-entry query reported that same library peak, so it does not establish a separate integration-unit admission receipt. Other workers were editing the shared tree, making comparisons to earlier measurements approximate.

Native compilation and execution were not started because existing native builds are waiting for capacity. The integration target must be compiled and run on an admitted runner; further splits are required for the library test unit.

## Command plan suite

The 31 KB command-plan suite now has its own integration target. Its private `set_transform` invocation was replaced by the equivalent public `gltfSetTransform` plan; all other existing assertions and fixtures remain. The suite calls public command, snapshot, viewer, mutation and editor contracts. Cargo metadata accepted the updated manifest. The measured remaining host lib-test peak is 939,741 bytes, 107 source files and 10,649 active lines; this is still above every admission cap and is advisory while other work changes the shared tree. The new target has not been compiled or run.

The 20 KB import suite mixes public receive, lifecycle and picker checks with direct private `received`, `bytes_of_controlled`, and `collect_controlled` checks. It is not safe to move wholesale behind the public contract without separating its private laws. The 42 KB editor suite and its live-edit module share private test and component helpers; their ownership needs further analysis.

A light `rustfmt --emit stdout` syntax check also queued on host recovery and was cancelled rather than competing for capacity; it supplied no syntax or compilation evidence.

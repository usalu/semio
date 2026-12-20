# Hub Dependency Binding Repair

The Process capture failed on the Hub workspace's managed dependency generation. `🌎️hub/node_modules` pointed to generation `569efd349c2e8f67ed0b`, which existed but lacked its binding receipt. The binding reader correctly refused the incomplete proof.

A scoped `repo dependencies sync --scope 🌎️hub` reached fleet publication but stalled without output for over two minutes after packaging. It was cancelled and retried with `SEMIO_FLEET_FETCH=off`. The native retry restored a version 4 `bindings.json` naming the exact generation and eight bindings, completed managed ownership verification and exited successfully in run `20261220T024917856Z-19850-7d0bk5`. A duplicate source-digest proof check was cancelled while waiting for capacity because the live matrix was already running. Its capture remains the proof check.

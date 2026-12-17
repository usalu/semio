# MCP task-plan surface

Installer `20261216T172123348Z-10946-7ll1vy` compiled the restored native lane owner and stopped at E0599: the MCP build runner calls the missing `BuildTool::returns_plan`. The authored build-surface policy defines `plan_task` as `run` with the bound `--dry-run: true`; unrelated JSON-producing tools, including other operations named plan, are separate. The surface owner now exposes that exact predicate, allowing the existing runner to avoid treating failed task-plan stdout as a successful plan while retaining ordinary diagnostic JSON.

A focused surface test asserts `plan_task`, `run`, and `units_plan` classification. The source parsed in `20261216T174513796Z-54513-yn7ikb`. Installer `20261216T174839746Z-60580-hsiowb` compiled the actual MCP library from cut `b03b5f471866`; the focused native test remains unrun.

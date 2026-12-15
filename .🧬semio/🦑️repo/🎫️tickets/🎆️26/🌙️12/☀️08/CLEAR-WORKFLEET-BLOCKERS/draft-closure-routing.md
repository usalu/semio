# Draft: route `repo run` through `closure` (round 10 item 4)

One-line change in `🕸️graph/🚪️admission/🟦️.ts`, `buildInvocationGraphSelectionV1`, last statement (applied and reverted at 21:55, not installed):

    const root={project:identity[0],target:identity[1],...(configuration?{configuration}:{})};
    return readBuildGraphSelectionV1(excludeDependencies?{kind:"tasks",tasks:[root],excludeDependencies:true}:{kind:"closure",roots:[root]});

Tests red with it (run 21:46-21:54, `sel.out`): "selected graph admission closes canonical source and producer owners...", "a task run that excludes its dependencies admits only its own owner..." (2 cases, still encode `tasks` for the plain run), "Pinned plan admission matches the Original graph scope and literal argument tail", plus the stored-selection schema test and the loader-text regex test. These assertions encode `kind:"tasks"` for a plain `run` and need `closure` with `roots`. Rust readers to extend (read `tasks` selections, must accept `closure.roots`): `🧭️selection/🏃️run-many/pinned_plan.rs`, `🧭️selection/🏃️run-many/🦀️.rs`, `🧮️task-model/🦀️.rs`, `🧮️task-model/🗓️dry-run/🦀️.rs`, `🧮️task-model/🗓️dry-run/🏗️execution/🦀️.rs`, `📥️inputs/⌨️command/🏡️resident/🧪️tests/🦀️.rs`, and the records inputs reader with its tests. Not compilable inside the 21:56 window, so left as a draft.

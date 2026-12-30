# 📤️ Two rules for outputs, in both engines

Asked for by the coordinator on 22 Dec. TypeScript: `0-options-env.patch`. Rust: slices 2 and 3. Same cases for both.

## 1. An output pattern that cannot be filled is never cached

Today: `{options.env.SEMIO_BUILD_MODE}` stays in the pattern, is read as a glob that matches nothing, and an empty entry is stored without a message. 51 declared outputs in the tree use it.

- `{options.<path>}` is filled from the resolved `execution` of the task (`{options.env.NAME}` from `execution.env.NAME`), with the lookup of `renderBuildTaskTemplateV1`, but never from the caller's environment: that is not part of the key.
- Not found, or not a string, number or boolean: the pattern is unfilled. The task runs and is not cached (reason `unfilled-output`). One line in English and German names the pattern, always, not only in a verbose run. The unfilled pattern is not captured and never counts as "not produced"; the others are treated as today.
- The output digest of such a task is incomplete, so a task that depends on it is not cached either (reason `unknown-dependency-output`).
- Entries already stored empty: the `outputs` part of the key holds the declared list with `{options.*}` filled. Only tasks with such a placeholder get a new key, so their old entries are never found. All other keys stay as they are.
- Consequence: a filled literal output that the task does not produce now fails a `cache: true` task, as every other literal output does.

## 2. An output that is itself a link is never stored and never replaced

Changed on 23 Dec (before: a link the task makes new was stored as a link). Reason: an entry holds the text of the link, not the files behind it. `@semio-tech/gis-gismap-js`, `@semio-tech/forms-js` and `@semio-tech/stdio-js` declare `{projectRoot}/dist`, which their build makes a link to a private output with a fixed name. Inputs A, then B, then A again: the entry of A would bring back the same link, with the files of B behind it, as a hit. A dependent would be keyed by the text of the link and not notice either.

- An output place is a declared literal output, or a path that a glob output matches. Links deeper inside an output folder are content of that folder and stay as today.
- Restore: if a link stands at an output place, or the entry itself holds a link there (older entries), nothing is changed, it counts as a miss and one line names the path.
- After the task: if a link stands at an output place, the run is not stored, one line names the path, and the output digest is incomplete, so tasks that depend on it are not cached either. It does not matter who made the link or when; nothing is read before the task.
- The task stays green, and a link counts as produced.
- Correct declaration for the three targets: the receipt file `{projectRoot}/.🧾️store/build.json`, as the other 79 producers of that protocol have it (`0b-link-outputs.patch`).

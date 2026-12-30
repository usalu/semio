# Photo transfer cancellation focus

The shared TaskManager displays document transfer tasks during photo intake. When keyboard users activated Cancel, the live row remained visible for asynchronous cancellation, but its focused button became natively disabled and Chromium immediately moved focus away.

The TaskManager now retains the button in the focus order with `aria-disabled` while cancellation is pending and guards its handler against repeat activation. It preserves the existing dimmed visual and cancellation lifecycle. This change applies to the shared task row, including photo transfers.

The independent Playwright browser fixture mounts the actual `TaskManagerTasksPanel` and `documentTransferTasksV1`, with authored UI styles and a controlled transfer owner. A language-neutral JSON fixture supplies the ordered photo names and progress. Before the fix, Chromium failed the focused-button assertion after Enter. After the fix, Chromium and WebKit passed at 320×480 in both English and German: localized Cancel and cancelling text, reported 25 percent progress, retained focus, exposed disabled state, and exactly one cancellation after two Enter presses. This is component-level browser proof; the backend is controlled and no native build or complete Remodel session was run.

At verification, TaskManager source SHA-256 was `927767279f4fd67fbfb3e617521108c125bff834d19ac2bac630b99083592896`. The separate document-load-effects source remained `cbe07cf6bd96ada42e3c5fc3ba47c060b90662301d12e4df6c37921b7eaeb3cf` and was not edited in this task. Fixture: `📜️photo-task-focus.tsx`, runner: `📜️photo-task-focus-run.mjs`, neutral inputs: `🧫️photo-task-focus.json`.

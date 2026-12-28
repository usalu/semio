# Editor navigation and interaction fields

## Scope and decisions

The preceding pass made verified changes to window and panel isolation. This pass addresses the value field and suggestion list shared by editors, plus a native draft lifecycle issue.

- Both renderers use the same JSON examples for ranking commands with tool options, preserving a choice across reordering, dropping an obsolete choice when the draft changes and distinguishing a suggestion from a confirmed option. German transliterations such as Tuer match Tür. This covers the tested labels, not every Unicode folding rule or translated alias.
- The native command state records a draft and row ID per window. Rendering and keyboard input locate the current row by that identity. Alt with an arrow opens or closes suggestions. An option found only by a substring needs an explicit choice. Commands, peer tools and window actions keep their displayed names. Space in a closed list stays available for multiword commands even when a similar tool appears in the results.
- Idle catalogue search keeps commands and repeat-last. A running catalogue tool uses the shared input in the tool band, with its current step as the accessible description. The shared worktree already contained the window activation logic and a new catalogue scenario. I connected the model, input focus behavior and layout, and reconciled duplicate declarations in the catalogue test and 3D camera hook. The 3D arrival test now passes the replacement document key from its fixture to both framing decisions.
- The native window retains a draft only for the same input and session state. The browser and native tests use the same transition cases. Releasing a native line also releases the keyboard choice.

## Browser verification

The original browser test reproduced Space activating a multiword command because the list included another non-command option. A separate case reproduced the missing German match. The React suites now pass 115 tests in six files, including the interaction's accessible description and session transitions.

The Chromium test used a long German prompt. At widths of 960, 320 and 210 pixels it initially measured a 24 pixel gap and overlaps of 10 and 26 pixels respectively. The prompt and field now share a vertical frame. The compact prompt scrolls independently and the wide band retains its normal height. The test verifies zero separation, exactly one painted divider at three positions across the line, the field description, and one submission. The panel and feedback run passed 45 tests in four files. The wider renderer run passed 964 tests in 48 files. The sets overlap. TypeScript checked 1,255 selected sources from an 8,271-file program without diagnostics.

## Native verification

Tree-sitter parsed eleven Rust sources. The standalone Rust check in [navigation.py](navigation.py) uses the production navigation and engagement-key modules with minimal data declarations. The first run passed ranking and confirmation. The second run also passed the display-label checks. Both runs executed the production selection functions in isolation. They do not exercise the linked renderer.

The refreshed project graph returned an empty target map for the native windows test package. The repository tools wrapper refused compilation because the compiler requires the Cargo launcher. I used the indicated repository launcher with a single Cargo job and debug symbols and incremental compilation disabled. The scheduler listed one preferred job, a floor of 2,112 MB and a reservation of 3,479 MB. The first capacity snapshot after six minutes still showed this job waiting, followed by the standalone label check.

## Outstanding verification

The linked Rust suite, complete editor visual review, assistive technology sessions and platform matrix remain unverified. The shared browser cases cover embedded editors and do not establish native geometry or full plugin coverage.

## Linked build follow-up

The linked navigation test stopped before execution with Rust E0061 in the retained tree. The cell walker still passed eight arguments to the five-argument frozen-column helper. The call now uses the row origin, while cell insets stay in the accepted layout. The [window action report](window-action-routing.md) tracks the new run.

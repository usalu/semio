# Areas chart keyboard gap

Current source inspection: the Areas render returns only the canvas when there are no omitted spaces. Its scene has an aggregate accessible summary (view, space count, group count and total), while its individual space selection targets exist only as canvas picks. The only tree in this window lists omitted spaces. The existing surface-description fix and preview audit do not establish an accessible equivalent for charted spaces.

A complete fix needs a virtualized, localized semantic list of charted entities and their area values, connected to the same selection domain, with selection state and keyboard operation verified in a mounted host. It must handle grouped/capped shapes and all three views without claiming that the visual geometry is individually selectable where it is aggregated. No implementation or browser verification was performed in this investigation.

The repository graph query failed because the sealed graph partition is missing; a registered node command was cancelled while waiting for capacity. No build or test was run.

## Semantic readout implementation

The Areas view now adds a windowed semantic tree for charted spaces using the same classified rows as its canvas. Each row has a localized name and target/designed values; it intentionally supplies no selection granularity because capped shapes can aggregate entities. Both charted and omitted sections reserve their first row. The readout is not a proof of keyboard selection or of a mounted screen reader experience.

The shared readout fixture has Rust producer assertions and an independent TypeScript verifier using Intl and Lodash. A Rust semantic-tree test checks the charted list. The independent fixture verifier passed through `repo tools exec --light bun` (1 test, 4 assertions; receipt `20261229T120614563Z-82412-pqdogw`). The queued test-file and focused Rust test requests were cancelled to avoid competing with release Cargo; Rust producer and semantic-tree validation remains pending.

Final source review found that Picture construction moved its row vector before borrowing it for the scene revision. The revision now computes before the move. The existing frozen release build predates this readout.
The same review removed a duplicated visibility token before the shared area formatter. The formatter remains accessible within the Areas module.

# Fleet Observation Cancellation

The dashboard stops a status watch by setting the collector's cancellation flag. The native collector previously waited for the reader deadline or for its result channel to disconnect. The daemon kept the previous wave marked running during that wait, which could delay a replacement watch by up to the five-second fleet reader timeout.

The Rust collector now resolves cancellation at its observation tick. A reader cancelled before dispatch opens nothing. A cancelled reader retains its physical slot until it and its attached observation workers return. The replacement wave independently starts readers whose slots are free. Busy readers become eligible as soon as the previous observer drains, up to the replacement wave's own deadline. A result recorded after its deadline cannot become a successful observation.

The live model shares the slot table across its clones, including the daemon's cancelled and replacement waves. Cancelled facts and late reports cannot replace its last successful results. The native workers, memory, rates and backlog readers retain the same slot while their child observations run. The fleet scheduler projection now reads inside the already bounded fleet worker, keeping physical scheduler I/O under its slot for the full read. The standalone scheduler command retains its bounded observation.

Run `20261217T045619359Z-85420-qm7pto` passed four tests of the exact Rust collection driver and eight independent SQLite cases under a 192 MB Repo grant. The timed tests held a reader beyond cancellation, started an independent section, prevented a duplicate replacement, observed release and recovery, and rejected late success. The changed fleet and scheduler sources passed Rust parser validation and the scoped whitespace check passed in `20261217T045736043Z-86395-4k21c5`. The integrated daemon and installed dashboard still require qualification with the current dependency closure.

The parallel MCP lane also reproduced and fixed cancellation of an accepted request while it waits for a handler. [Queued MCP request verification](native-mcp-queued-request-cancellation.md)

The parallel dashboard lane moved keyboard-prefix expiration ahead of input dispatch and checked the deadline transitions against the SQLite oracle. [Keyboard prefix verification](dashboard-prefix-deadline.md)

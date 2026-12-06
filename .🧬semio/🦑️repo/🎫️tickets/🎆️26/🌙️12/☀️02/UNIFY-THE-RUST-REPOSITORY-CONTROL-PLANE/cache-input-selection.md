# Cache input file selection

The Semio scheduler reads the physical inventory through its owned port, then chooses paths for each cacheable task in TypeScript. Digest and action-key workers already have Rust paths. In three samples over a verified 173,721-file snapshot, the seven literal workspace input patterns of a real test-discovery task selected 74,081 paths in 386–394 ms. The median was 389 ms. These measurements exclude named inputs and dependency inputs.

A comparison of the existing Rust workspace Pattern implementation with Bun.Glob evaluated 28 patterns over 1,110 inventory paths, including dotfiles, Unicode and three directory depths. The 31,080 comparisons found divergences for leading negation and double stars embedded in path segments. For example, Rust and Bun disagree on whether `x**a` matches `x/a`. Reusing the existing matcher as a drop-in replacement would change cache keys. The common recursive, brace-alternative and literal patterns in this finite corpus agreed. The native route uses only a tested portable pattern subset and returns the full query to the original selector for leading negation, escapes, embedded double stars, character classes or brace expressions. A batch should receive the inventory once and return selected indices under the same plan and resource control. Preserve ECMAScript path ordering when forming action keys. [Differential results](🗑️generated/routes/cache-pattern-differential.json) · [Rust probe](probe-cache-input-patterns.rs)

## Compiled Rust matcher

The owned workspace matcher now recognizes exact paths, recursive literal basenames and recursive literal suffixes from the compiled tokens. These patterns can compare UTF-8 bytes directly without allocating a character vector for every candidate path. The default matcher and the ordered rule set share the same implementation. Other patterns retain their existing token semantics.

On the same seven published task patterns, three optimized native trials on the held inventory took **170–172 ms before** and **14.6–15.4 ms after**. Both versions returned the same 74,081 paths in the same order as Bun.Glob. The SHA-256 of the joined paths was `af35063da8355d6c5c63e7f473b7dbb7c2705ec35580a57eeebd5ff110818654`. Sixteen workspace library tests passed, including a neutral corpus comparing the accelerated path with the complete token matcher. This is native matcher time. Task inventory acquisition, IPC, cache keys and scheduling are separate costs. [Measurements](🗑️generated/inventory-patterns/result.json)


## Issued worker and selection contract

The native launcher advertises its own private selection port. Semio opens it at most once per admitted scheduler closure, and only for an inventory with at least 8,192 records and a query with at least three broad include patterns. It uploads the already owned inventory once using slash-boundary prefix rows measured in ECMAScript code units. The Rust worker verifies strictly increasing UTF-16 order and bounds before using compiled workspace patterns. It returns a compact bitmap of inventory positions, and the original scheduler validates the bitmap, reconstructs the ordered list, and uses its existing file observations, action keys and cache publication. A hint that crosses the scope or pattern bounds defers the complete query. Cancellation follows the same issued resource control, and the owned channel retires the child after the last query. [Exact files](cache-input-selection-materials.txt)

The neutral cases cover exact paths, duplicate include rules, directory-specific excludes, recursive matches, and the ECMAScript surrogate ordering case. The real Rust worker and independent Bun selector matched 21 assertions over the public fixtures for the private protocol, including full deferral of leading negation, embedded double stars, escapes, braces and character classes. An additional six assertions through the production TypeScript port and actual issued process channel preserved the final Semio action key, refused a substituted inventory, and completed the scoped child. [Shared cases](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🔧️tools/🐙️semio/📥️cache-inputs/🔍️selection/🧪️tests/🔣️.json) · [Owned-path fixture](verify-cache-selection-owned.ts)

A separate 119-assertion differential test compared every supported rule in its generated pattern set as both an inclusion and exclusion over dotfiles, Unicode scalars, carriage returns, line feeds and multi-level directories. It also checked whole-query refusal for eight unproved pattern spellings. [Differential receipt](🗑️generated/routes/semio-selection-differential.log)

An issued cancellation test observed the live selector's process ID and start time, cancelled a pending selection through the scheduler signal, and verified the exact child had been reaped. The full standalone and owned-channel differential run passed 130 assertions. The scoped production and fixture TypeScript check completed with zero diagnostics. [Cancellation receipt](🗑️generated/routes/semio-selection-cancel.log)

## Paired performance

Seven alternating runs used the exact 173,721-file sealed source roster, the seven workspace patterns of `@semio-tech/repo-test-domain:test-discover` and the optimized first-party Workspace matcher. Both selectors selected exactly 74,081 positions and produced ordered JSON path-array SHA-256 `bedf91c15a0f7299faad376bc31c5ff7e3a03c3e38cc1e704efa3c157d102310`. The bound inventory was 6,182,200 bytes. Each native result was 43,477 bytes including its envelope.

| Measurement | Median |
| --- | ---: |
| Retained TypeScript selector | 456.82 ms |
| First native selection including pack, process startup, transfer and readback | 316.82 ms |
| Reused native inventory selection | 32.45 ms |
| Inventory packing | 88.95 ms |

The direct-pipe samples measure the process exchange independently of the task cache and public run lifecycle. Another five alternating pairs used the actual issued owned channel over the same files and patterns. Median retained selection took 548.29 ms, compared with 400.22 ms for the first native request and 36.70 ms when the channel already held the inventory. All five outputs matched. The actual owned-channel suite passed 17 assertions. [Owned timing samples](🗑️generated/routes/semio-selection-owned-real.log) The unoptimized Workspace library was slower, at 1,443 ms first and 1,105 ms reused in its earlier run. [Benchmark driver](measure-cache-selection.ts) · [Exact optimized samples](🗑️generated/routes/semio-selection-optimized-packing.log)

The public pinned-Graph comparison uses cacheable real tasks with 8,200 unselected inventory decoys. It checks retained cache population, German native restore without re-executing a child, and a native cache miss after changing one selected file. This acceptance remains pending an integrated candidate. [Public fixture](verify-dashboard-captured-run.ts)

## Frozen public candidate

The immutable candidate has SHA-256 `34ca245997d5c686f8b381ca50acf2b09bd524e810cf6187a7058609926bc7b5` and 35,893,680 bytes. The captured Source manifest names digest `6ca39d83d871a40205b9c4da1c9273f9c44a90a3c395b641c15f218e7cccb38f`. The held-Original fixture remains prepared against the frozen binary and the installed retained predecessor. Nativeaudit's separate stock proof released its prospective private namespace before dependency provisioning. The latest host and private volume measurements at that handoff were 9.575 GiB, below the dependency owner's 12 GiB floor. The cache-key execution comparison has not started.

## Requalified released Source and host constraints

The 6ca intermediate binary remained intact, but its source snapshot had already been retired. The successor a0b74 accepted release generated executable SHA-256 `31151c26979fb4ee236bc09c130426ad75c81badf28fb3fe6942475347cc4474`. Its sealed Source contains all ten published selector material witnesses. The public gate uses that preserved pair and the pre-selector accepted 279a executable `17648e3b8d0a5d1fa1f7d66d3c3462b407872ed949664adcc6b44b1337df21a7` as retained comparator. [Snapshot-holding gate](run-cache-selection-held.mjs)

The managed attempt staged 3,380 Source files and recorded 11 newer checkout-only paths absent from the older cut. The explicitly identified Storybook fixture companion and dependency lock were physically witnessed separately because they lie outside the release compiler Source selection. Real public dependency synchronization started and passed implementation Source capture/materialization. Host space fell to 11.12 GiB and then 10.65 GiB during scoped collection, below the dependency command's 12 GiB reserve. The 65-second fixture deadline canceled the child and the private workspace retired. The comparison had yet to submit a cacheable action. Cache mode now uses the same 150-second dependency window as the previously successful stock fixture. It keeps both the actual storage reserve and the managed precondition.

The second exact a0b74 public attempt substituted a pinned physical dependency view solely for fixture preparation. The actual public build still reached `dependencies.ensure` and opened its ordinary managed dependency image. Its owner reported a 27,826 MiB floor versus 12,803 MiB available and left the image uncreated. The private root retired. This confirms that a verified module view alone cannot satisfy public runtime provisioning. No task execution, native cache selection, or retained-key reuse was observed in this run. [Actual public attempt](🗑️generated/routes/semio-selection-public-a0b74-physical.log)

The exact a0b74 implementation opens the declared dependency partition before inspecting the parser bootstrap receipt. It authenticates the binding and both installed parser packages inside that partition. The pre-birth image guard takes its threshold from the partition policy before package enumeration. A task with no package dependencies still reaches that gate. An existing correctly provisioned fixture that the owner accepts, or sufficient free space for a new partition, remains necessary for the ordinary public comparison.

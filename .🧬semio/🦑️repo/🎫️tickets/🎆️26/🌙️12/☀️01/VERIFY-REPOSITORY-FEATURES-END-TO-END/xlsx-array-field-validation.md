# XLSX Array Retained Field Validation

`xlsx-array-field-cursor.rs` stages bounded native command validation. It reuses the actual `ArrayRangeCursor`, scans surrounding range whitespace one Unicode scalar per turn, then parses one range byte per turn. Only after a valid range does it check the formula `=` prefix and scan leading Unicode whitespace. It copies the complete formula body without trimming one scalar per turn into a separately quoted allocation, preserving the existing `xlsx_array_create_fields` result and error ordering. It binds the range and value pointer and extent, blocks underfunded copy, allocation, work and release grants, and seals and retires its formula owner on cancellation. The original command and sheet string remain with the caller.

The language-neutral `xlsx-array-field-cases.tsv` covers both refusal precedence and successful Unicode, absolute, leading-zero and boundary references. The independent Python fixture oracle passed two tests, including openpyxl 3.1.5 comparisons for valid ranges. The isolated Rust harness imports the actual live range cursor and passed five tests: the live cursor test, fixture cases, underfunded grants and cancellation prefixes, source rebinding, and long whitespace plus formula copying. It compiles only the staged standalone cursor, not the crate, worker or Store; the test binary was deleted with its temporary generated directory.

The cursor is not installed. Its grant type is a standalone proposal, not the framework `StepContext`/OriginalConstruction protocol. Integrating it requires source-bound framework admission and actual receipt accounting (including allocation overcapacity on refusal), funded phase sealing and controlled retirement of the original typed command, transferring the sheet owner and resulting formula to the prefix under a quote, exact diagnostics and locale handling, and mounted cancellation and failure tests. The standalone cancellation test does not observe heap receipts or prove the mounted lifecycle. The third-party comparison covers successful A1 bounds only, not formula evaluation, error wording or cursor scheduling.

### Validated field handoff

The field cursor now transfers the original sheet String and validated formula through a combined quote. The staged Store adapter separately checks the captured issuer and reserves a full prefix-birth quote before it moves the fields and read or clones the workbook alias. The standalone harness now uses a checkout-relative source path.

All six Rust tests passed. The added test showed that premature and one-byte-underfunded transfers leave the sheet allocation in place, the full grant moves the same allocation, and a later transfer is refused. The Store adapter passed syntax parsing. The typed command receiver and full mounted grant accounting still require integration.


## Live original-string validation

The Base editor shares one validation cursor between its current command implementation and the retained worker input. The cursor reuses the actual A1 range parser and explicitly handles surrounding Unicode whitespace. It checks the range first, then the equals prefix and nonblank formula. The original expression stays in its owned command string. Validation needs no second formula allocation and changing either source allocation is refused. The paid retained entry advances one unit under the original Source and charges a fixed metadata envelope. The full-grant cold call can advance the same cursor in one invocation.

The isolated test compiled the new production cursor with the actual A1 range parser. Both laws passed, including one-unit versus full-grant parity, no progress at zero work, foreign allocation refusal, and neutral Unicode and boundary cases. The independent OpenPyXL fixture oracle passed both tests. The scoped formatter and diff checks passed for the changed files. Production still needs the registered worker to drive this paid validation and the later formula ownership transfer.

The mounted array reopen law now expects the fixture helper's decoded occupied-range fault, then drives any remaining result settlement. The helper eagerly acknowledges the fault page and returns the fault as an error. The earlier success test assertion expected that helper to return the Fault lane as a successful receipt.


## Original formula compaction

The retained formula owner now removes the opening equals sign by shifting bounded spans within its existing String allocation. The raw byte owner stays private while the UTF-8 suffix is being moved, and early transfer is refused. The move never allocates a second body. The intake checks the actual ASCII prefix in release builds and the typed fields expose only immutable getters outside their owner. A completed expression retains its original pointer and capacity. The native original-work law also covers the paid byte turns, one-short grant, final transfer and retirement.

The focused optimized Rust harness verifies exact neutral expression bytes and pointer preservation, partial multibyte ownership and the release-build ASCII precondition. Native job wiring still needs to call this component.


## Original input lifecycle

The extracted XLSX command package now owns the original typed array input from receipt through validation, formula compaction and transfer. It holds the original sheet and range while the cursor advances. It can transfer the complete expression to the preview once, then seals input work and drives the remaining owners through the Store's original retirement helpers. The original source binding is checked on work and on close. The close entry quotes validation metadata before discarding it and advances retained owners incrementally.

The native fixture law covers 49 cut points across input validation, formula compaction and post-transfer cleanup and compares the original sheet and formula pointers. A detached Rust compile of the actual input, validator and compaction sources, with a shaped source and retirement context, passed the same exhaustive cursor sequence and the actual A1 parser law. Rust parsing and scoped diff checks passed. The native fixture and registered editor command remain open, and the managed package-split snapshot predates this input lifecycle.

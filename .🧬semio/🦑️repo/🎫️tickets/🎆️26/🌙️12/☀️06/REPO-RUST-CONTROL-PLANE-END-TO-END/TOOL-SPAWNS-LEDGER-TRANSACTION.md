# Private Tool-Spawn Ledger Transaction

The existing `--prune` route scans against a module-loaded ledger, calculates the new test entries, writes a sibling temporary file and renames it over the ledger. It currently provides no expected SHA-256, revision comparison, retained predecessor or rollback operation. The command owner and its production mutation path were left in place.

The native planner preserves the existing ledger schema, English and German reason member order, duplicate-entry semantics, and canonical row rendering. A standard prune keeps authored row order, removes stale rows, and caps existing allowances at the observed counts. The explicit accept-new mode follows observation order and allows added or increased counts. Production and declared observations do not produce entries. Integral decimal and exponent spellings retain their JavaScript meaning through the shared ordered JSON decoder. The private planner accepts counts within the cross-language safe integer range.

The transaction reads the physical ledger through the existing workspace owner, compares the precise bytes to the supplied SHA-256, and binds publication to that file revision. The workspace owner retains the authenticated predecessor and emits its existing publication events. A successful receipt carries the predecessor bytes and the exact published revision. An explicit restore uses that revision as its comparison authority. If a later edit owns the path, the restore preserves it and returns a conflict. The same workspace owner supplies the recovery location when publication races or a later write lands before final observation. The private operation does not attempt an unsolicited rollback from such an error.

## Verification

- The TypeScript reference ran the existing schema, prune and render functions in `20261216T051232669Z-94655-z8v3hp`. It produced five neutral replacement plans and refused four invalid ledgers. Python’s independent ordered map and JSON serializer reproduced the five resulting byte strings.
- Focused managed Rust run `20261216T051239222Z-94809-vj2e7r` compiled the actual planner, workspace owner, and hash source. The disposable fixture verified publication, SHA checks, successful restoration, the refusal of repeated or stale restoration, cancellation during staging, refusal when a competitor writes before publication, and recovery after a subsequent writer lands after publication. The last case preserved the subsequent bytes at the public fixture path and verified that the predecessor was readable from the workspace recovery location.
- All fixture writes occurred under the ticket’s disposable generated directory on native macOS. The retained TypeScript and Python drivers reproduce the proof. Neither the live repository ledger nor its public mutation route changed, and no Cargo lane was started.

## Native command wiring

The post-cut native tool-spawn package now routes the existing prune flags through this transaction. It retains the bounded ledger document from the physical checkout, scans direct test spawns using the authored registry, and admits the subsequent update only against that ledger digest. A workspace revision comparison supplies the final write authority. Unsupported prune options and incomplete source custody refuse the native write. The registered Git listing retains its existing read-only arguments.

Native selector rules and the retained runtime parser passed exact mounted Rust tests in `20261216T070735878Z-68777-sankli`. Independent fixture evaluation passed six route cases in `20261216T070717179Z-68475-w9z8d3`. The current macOS authored census measured the full native policy at 3,524 active lines and the consuming CLI at 15,243, with 3,257 lines of CLI headroom `20261216T070848578Z-70816-giebbo`.

The isolated package test is prepared for the managed dependency archives. It uses a disposable registry and ledger with a synthetic Go test containing a registered spawn. It checks refusal after cancellation, exact row pruning, and preservation of a later writer. The frozen release under qualification predates the package extraction and this routing change.

## Native policy package qualification

All four Rust package tests passed on macOS `20261216T071746791Z-87454-hiixdc`. The test binary compiled the complete current policy package, including the native scanners and transaction. The schema validator, physical workspace, hash and serialization dependencies came from the managed `q0571dd` lane. The focused run built only the still-missing syntax or tool-registry leaves from that lane's frozen source cut. The tests covered runtime source decoding, prune precedence, real source scanning with ledger publication, cancellation, competing ledger changes, and receipt-scoped restoration. The current CLI entry glue awaits the next complete signed build. [Reproduction driver](cut-component-probe.py)

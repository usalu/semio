# Funded Native Pre-Open Staging

The persistent Native funded child factory now accepts an optional stager. The common reservation runner supplies the exact issued parent reservation, allocation request, and sibling writer proof. It checks the original parent before and after the callback and closes the staging check when the callback settles. The runner joins stage completion before exposing the ordinary reader body.

The existing persistent create command invokes staging after the claimed sibling directory and empty mount root are durable. It runs the existing host commitment admission first and uses the existing owned-command boundary. The staged backing must be the same `fixed.dmg` as normal persistent creation and meet both the file-size and 512-byte block watermarks. The persistent creator captures bounded backing identity before propagating a stage error through the existing rollback. Existing cleanup refuses unknown receipt-owned inventory and retains the parent journal charge if physical removal cannot be proved.

The compiler-specific detached port still needs an adapter for the original Rust writer, durable compare-and-publish for `substrate-birth.json`, and the accounted Native commands. The backing basename already agrees between the compiler birth and persistent Native create protocols. The compiler receipt adds a sibling entry beyond the existing generic clean inventory. That entry needs a verified retirement owner before a receipt-bearing failure can safely reclaim its parent charge.

Four focused tests passed with 74 assertions in `20261217T091813321Z-18172-crhrl5`. The neutral corpus enumerates the real runner and persistent command checkpoints. SQLite independently compares ordered checkpoint rows, including a reversed-order rejection. The same run exercised the pre-existing transaction, request-chain, and entered physical settlement checks. Both changed production modules loaded together in `20261217T091731709Z-17473-t4sb9p`. No test invoked real backing commands, mounted an image, or issued a production reservation.

```sh
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🏃️process/📦️artifacts/💾️cache/🧹️retirement/🧪️tests/🟦️.ts' --test-name-pattern 'stages the original funded sibling|orders the actual funded transaction|traces original request|requires actual entered physical completion'
```

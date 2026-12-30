# 💶️ Status names booking, measurement and charge

a. `repo capacity status` printed the booking only; a charge showed on idle grants alone, and the spare memory could not be re-added.
b. Every `running`, `quiet` and `reclaimable` line now reads `… MB reserved, … MB observed, … MB charged`; a second head line reads
   `spare = available [- light lane] [- compressed and swap charge] - floor - not yet resident [- managed budget]`. The waiting line is unchanged.
c. `--json` carries the existing `evaluation.grantCharges` (schema `GrantCharges`, the rows of `--charges`); above 16384 grants it is left out.

The charge is what the ledger commits for the grant: its charge, or what is resident when that is more. A lent or nested grant shows 0 (counted nowhere or in its parent).

Shared corpus: `host-capacity/🧪️tests/💶️charge-line/🔣️.json` (TypeScript, Rust, Python oracle). Text parity of the two renderers: `⌨️command/📋️status/🧪️tests` with `SEMIO_NATIVE_CAPACITY_CLI`.

## State

**Nothing run** (waiting for TESTS OK); the Python oracle agrees with the written lines. Rust not compiled.
The catalogue (schema) is in the TypeScript patch and is embedded by Rust: compile only with the Rust patch applied too, else `{committed}` prints literally.

## Apply

    sh apply.sh --apply                                                    # TypeScript
    sh apply.sh --apply capacity-charge-line capacity-charge-line-rust      # both, for the next compile

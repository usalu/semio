# Focused post custody regression attempt

The regression `post_custody_completes_each_ready_projection_in_its_original_work_action` is a lib unit test in `semio-os-store-replay-operation`; its language-neutral fixture resolves at `🎮️operation/🧪️tests/🧫️fixtures/👁️post-turns.json`. The test captures an owned scalar post, drives original and mutable projections through the actual original-work receiving harness, checks projection-drive turns settle in their original work action, and drains custody. This review is static; it has not been compiled or run. The test only covers immediately ready owned projection, not an arbitrary producer that genuinely returns Pending.

The prior native lane had no reusable replay lib test binary. The exact-member command below was submitted through `repo` with one worker. The capacity guard placed it behind the held BIM command and reported inadequate memory; its initial cargo reservation required 1550 MB, exceeding the requested 1536 MB ceiling. The request was cancelled by SIGINT while still in the capacity queue, exit 130; no Cargo planner, compiler or test ran. This preserves memory for the higher-priority component. A future rerun requires an appropriately sized scheduler admission and a source snapshot matching the current tree.

```sh
SEMIO_SOURCE_SNAPSHOT_MODE=off repo cargo --store=shared --configuration=prototype --parallelism=1 -- test --locked --manifest-path '🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🔁️replay/🎮️operation/📦️packages/🦀️rust/Cargo.toml' --lib post_custody_completes_each_ready_projection_in_its_original_work_action -j 1
```

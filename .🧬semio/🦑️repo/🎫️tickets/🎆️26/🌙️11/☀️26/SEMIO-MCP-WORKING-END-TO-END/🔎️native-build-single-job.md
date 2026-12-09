# Native component build ran one local unit at a time

## Cause
- Source of the "1": `planCompileUnitsV1` (`🏗️build/🎟️capacity/🧮️units/🟦️.ts`), limit `reservation`. The log says it: `[compile-units] component build: 1 of 10 cores planned ... the memory the machine admission reserved carries only this many rustc units at the worst case of the largest ones`, then `granted ... -j1`.
- `cargoUnitsFittingV1(reservedJobMegabytes)` is called without targets, so it sums every authored worst-case class (2150+1536+1450+1450 MB). The parent grant was 4 jobs / 4679 MB (about 3143 MB above the fixed block), which fits one such unit.
- That decision becomes the capacity lease (parallelism 1), then the jobserver token count (`localCargoJobserverTokensV1`), `CARGO_BUILD_JOBS=1`, and the serial unit-growth mode (`serialFinalUnitGrowthV1` needs tokens==1), so the broker budget stayed 0.6-0.8 GiB (`charged x/y`).
- The jobserver, broker and `charged` figure only follow from the lease; the grant's jobs (4) were a looser limit.
- Secondary: the parent grant started at 1 of 8 jobs and grew to 4 before the component began; the jobserver size is fixed at start and does not follow later growth.

## Regression from the carried-grant change?
No. The Rust `repo cargo` carried grant is not on this path: the `[native-build]` driver is TypeScript and reads the grant row itself. The reservation fit predates today's change.

## Fix (TypeScript)
- `readCompileUnitsHostV1` / `compileUnitsForHostV1` take `reservation:false`, which leaves out `reservedJobMegabytes`.
- The component pass (`📦️artifacts/🏗️native-build/🧩️component-pass/🟦️.ts`) passes it: its memory broker admits each unit by predicted peak and grows the grant for large ones, so the worst-case fit meant for plain `repo cargo` is not needed.
- With the same grant the plan is 5 local units (half of 10 cores) instead of 1; the memory budget stays the grant's.

## Test
`🏗️build/🎟️capacity/🧮️units/🧪️tests/🟦️.ts`: new test with a 4-job / 4679 MB grant row: default plans 1 (reason reservation), `reservation:false` plans 5.

## Deploy
TypeScript only: no Rust reinstall, no promote. Applies to the next `repo run` that pins the tool code; running builds keep their pinned code.

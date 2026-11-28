ready to land: /private/tmp/claude-501/-Users-ueli-Documents-semio/d46ba24c-3b9b-4d25-a9e3-98d017e63f8b/scratchpad/RCF/so (gate check pending (train); land order: after the crate semio-plugin-interpreter fits its source boundary again, see below; independent of stage-grant-record)

# ⏲️ Handover: per-step time limits and fail-fast first-open probe (lane RCF)

Deutsch: Übergabe der Zeitgrenzen je Schritt und der sofort scheiternden Sonde der ersten Öffnung.

- Ticket: 26/11/28 GENERATED-RECORD-CODECS-WITH-ROUND-TRIP-LAWS-AND-A-FIRST-OPEN-SPEED-FLOOR (report `first-open-speed-floor.md`).
- Lane `record-codec`.
- Command: `repo land --rebase --lane record-codec --wave "Wave 1127" <path above>`.
- 8 staged files. The bases were re-checked at 20:55: all 8 equal live.
- The stage lives in a session scratchpad. If it is gone, ask the ticket's session to restage it.

## What it changes

The bench `🔓️open` lane and the Rust probe `first_open_speed_probe_of_a_real_plugin` (`🔬️owned-instance-open/🦀️.rs`):
- Every probe step has a time limit: `build` (the cargo build up to the first progress line), `compile`, `instantiate`, each `turn`, and `answer`.
  - `answer` is one codec genesis of the artifact kind `s.dag.dag`, the "processing one answer" hot path.
  - `build`, `compile`, `instantiate` and `answer` limits are declared per scenario.
  - The `turn` limit is derived and not declared: `ceil(quantum × 1000 / gate)`, where the gate comes from the objective table (2,500 ms at today's 8 M fuel/s). A turn slower than that already runs below the floor.
- The Rust probe prints `FIRST-OPEN-PROGRESS` begin/end lines per step. A step that ends over its limit prints `FIRST-OPEN-LIMIT` and panics at once (the native benchmark test enforces it on its own).
- The TS runner watches the running step on an injected clock and kills the probe the moment it overruns, naming the step in English and German. A hung turn fails after 2.5 s, not after the 30-minute test budget.
- `FIRST-OPEN` now also carries `compileMs`, `instantiateMs`, `answerMs` and `slowestTurnMs`.

## Proven, read only, never ran

- **Proven on a worker** (g1-m15, through the production test-file remote port, proof overlay of the staged `🔓️open` folder): 11/11 tests pass.
  - That includes the limit and overrun laws against the extended Python oracle, Ajv on `Limits`/`Overrun`/`Progress`, the fail-fast build/turn/answer overruns on a fake clock, the probe-reported overrun, and the CI job law.
- **Never ran: the staged Rust probe.**
  - I only read it: it uses the same APIs as its neighbouring tests (`compile_component`, `codec_genesis`, `MINTED_DOCUMENT_ID`, `codec_budget`).
  - The train's Rust check is its first compile.
- **Blocker, found on worker g1-m15 at 20:50 by running the live probe:**
  - `repo cargo` refuses before the compiler: `Rust crate semio-plugin-interpreter exceeds its source boundary before the compiler: 21 of 32 files, 263281 of 262144 bytes`.
  - The live crate grew today (`🏗️instance/▶️invocation`, 15:58).
  - Every native build of the plugin host is refused, so the live speed floor cannot measure, and this stage's Rust check cannot pass, until the crate is split. Raising the ceiling is not allowed.
- An earlier worker run (g1-m01) failed with `Undeclared original Repo build selection`. The cause was the proof's own environment: it passed the test-file's `SEMIO_*` variables to the nested `repo cargo`. The bench does not do that, because it strips them with `incrementalChildEnvironmentV1`.

## Calibration (still open)

The limits are provisional: build 1,500 s, compile 30 s, instantiate 10 s, answer 10 s. Recalibrate the gate, the goal and these limits from the first real `FIRST-OPEN` line, once the interpreter crate builds again.

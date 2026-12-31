# 🚧️ A carried source lets a macro read the worker's checkout

Found by change-sets, 30 December 2026, 23:19, drawing check on g1-m17. Everything below read from code at 23:25; nothing tried.

- The macro looks upwards for the root of the repository. The bound `inside_input_root_v1` (`🏗️native-build/📥️resources/🧮️compiler/🦀️.rs:51`) holds only when `SEMIO_OFFLOAD_INPUT_ROOT` is set. `cargo carried` does not set it (`🛰️remote-operation/👷️worker/🟦️.ts:131`, `CARRIED_SOURCE_POLICY_V1.environment` has only `SEMIO_OFFLOAD`), so the macro takes the whole machine for its own workspace. The lane lies in `.cache` below the checkout, hence it climbs into the live tree of the worker.
- Harm: a compile result can depend on files of that machine, also unsent ones. Seen: wrong refusal, exit 1.
- Stored units: no sign that a wrong one is kept. A unit whose macros record what they read (`SEMIO_COMPILER_RESOURCE_ROOT` in its dependency file) is never stored or shared (`🗃️unit-cache/🔏️key/🔗️sources/🟦️.ts:87`, `📜️script.ts:439,461`), and the files are registered with the compiler. By reading only; not checked in g1-m17's store.
- Proposal: set the input root to the lane for a carried source.

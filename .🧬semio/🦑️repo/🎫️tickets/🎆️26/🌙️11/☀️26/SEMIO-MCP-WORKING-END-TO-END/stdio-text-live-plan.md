# Stdio Text Live Export

The registered owner is `stdio-text`, with editor `s.stdio.txt@utf-8/*#editor`. Its descriptor declares `s.stdio.txt@utf-8` through app IO, declares the natural-file save command, and has no owner JSON import for the text dialect. Its authored genesis snapshot has zero lines and no trailing newline. The new flow therefore creates the real genesis document without an initial JSON payload.

`🧪️flow-e2e-stdio-text.jsonl` calls create, open, validate, snapshot, native-file export and archive export. It checks the exact owner and both output ports, their declared ordering, the app's one advertised format, and the decoded bytes. The UTF-8 output must be empty and its archive must contain bytes. This keeps empty-file handling and archive routing visible as separate cases.

The flow requires a compiled and staged `semio-hub-stdio-text-component` and a gateway with the current export metadata code. Fixture parsing and source checks can run independently. The live flow awaits those builds.

## Transcript verification and publication gate

The stock catalog identifies `stdio-text` at `🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/🔤️text/🧩️component/📦️packages/🦀️rust`. The owner-derived prototype model key is `92fd2e283ff957d2dc355db2`; no matching model directory or named component WASM was found in the ticket model root, `.cache/b/p/m`, or native published store. No authenticated staged text guest is currently available.

The generic flow runner checks tool outcomes, but did not check export payloads despite the earlier note. `stdio-text-verify.py <complete-flow-jsonl>` now verifies the seven actual call records, shared artifact ID, selected owner, declared ports and format, strict base64 and byte count, empty UTF-8 output and nonempty archive. Run the existing flow with an isolated folder and a real matching `NATIVE_ENV`/`NATIVE_BINARY`, capture its complete stdout under `🗑️generated`, then run `repo tools exec --light python -- <ticket>/stdio-text-verify.py <transcript>`. The independent synthetic verifier law accepted one valid transcript and rejected three modified exports; SQLite independently checked byte lengths. This validates the verifier only, not a live Text run.

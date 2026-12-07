# 🩹️ Export Call Wall

Apply from the repo root: `patch -p0 < export-call-wall.patch`. Dry-run applied clean (`patch -p0 --dry-run`); not compiled, built or run.

## Defect

`artifact_export` runs four sequential walls that share no clock: guest open (`INSTANCE_OPEN_WALL_BUDGET`, 210 s), document load (`DOCUMENT_LOAD_WALL_BUDGET` 150 s plus a 60 s cancel settle), the `MediaOut` command loop (`COMMAND_RESUME_WALL_BUDGET`, 60 s) and, inside it, `await_response` (a fresh 60 s). The budget comment claims they fit the MCP client's 240 s per-call budget, but only the load pair does (8 + 150 + 60 = 218 s). A load that settles late, or a slow open, leaves the later walls free to run the call past 240 s, so the client kills it instead of receiving the typed `BUDGET_EXCEEDED`.

## Change

| File | Change |
|---|---|
| `🔀️dispatch/🔌️channel-port/🦀️.rs` | `ActivationScope` gains `deadline: Option<Instant>`, `with_deadline`, and `clamp_before(at, reserve)`. `new` keeps `None`, so every other caller is unchanged. |
| `🗿️artifact/🦀️.rs` | `EXPORT_CALL_WALL` = 225 s (240 s less 15 s for the fault to travel); `artifact_export_handler` arms its scope with it. |
| `📂️documents-and-backbone/🦀️.rs` | Load wall clamps to `deadline - 60 s`; the cancel settle (`settle_by`) clamps to the deadline. |
| `🔁️exchange-turns/🦀️.rs` | The command loop and `await_response` walls clamp to the deadline. |
| `🧩️instances/🦀️.rs` | The guest open wall clamps to the deadline. |

Detached scopes (ordinary commands, actions, validate) carry no deadline and keep their old walls.

## Tests Owed

Language-agnostic rows for `clamp_before` (no deadline, deadline far, deadline inside the reserve, reserve larger than the remaining time), read by the Rust test and a Bun test, then `repo test` on `semio-os-mcp-port`. Not written here.

# 🩹️ Natural File Port

Apply from the repo root: `patch -p0 < natural-file-port.patch` (independent of `export-call-wall.patch`). Dry-run applied clean; not compiled or run.

## Finding

`artifact:native` is a reserved ABI port, not a manifest port: no plugin lists it in `io.ports`. An app declares a natural file by mounting the framework `saveArtifactFile` and `openArtifactFile` commands (`mount_natural_file_commands`), and the txt descriptor already carries them with `formatKind` `s.stdio.txt@utf-8`, `.txt`, `text/plain`, plus `io.exportFormats`. The guest already serves the port (`produce_media`, `NATURAL_FILE_PORT` branch, `encode_natural_file`), and the shell Save File path uses it. Only the MCP host never offered it: `app_media_out_ports` read `media_outputs` and `io.ports` and added `artifact:out`. So no manifest, descriptor or guest change is needed for txt, and none is staged.

## Change

| File | Change |
|---|---|
| `🧩️artifact-app-frames/🦀️.rs` | `app_media_out_ports` hands the declared out ports and the command ids to the new pure `media_out_port_ids`, which adds `artifact:native` when `saveArtifactFile` is declared, before the `artifact:out` archive. |
| `🧪️tests/🧫️fixtures/natural-file-ports.json`, `🧬️schema/natural-file-ports.json` | Language-agnostic rows (codec app, no codec, declared port first, declared `artifact:out`, open-only). |
| `🔬️quick/🧭️plugin-capability-routing/🦀️.rs` | Rust test over the rows. |
| `🧪️tests/🟦️.ts` | Bun test: Ajv schema check plus an independent SQLite ordering oracle. A third-party library for the pure function is the SQLite `group by ... order by min(pos)`. |

## Effect

- `artifact_export` of `s.stdio.txt` without `format` now answers the plain text (`format: artifact:native`, `.txt` bytes); `format: "artifact:out"` still answers the archive. `unknown_export_format` and `availablePorts` pick it up through `media_out_ports`.
- Blast radius: every plugin that mounts a natural file codec (html, svg, stl, ifc, ...) now defaults to its natural file; the archive stays one `format` away. If that is too wide, swap the push order in `media_out_port_ids` so `artifact:out` stays first and only an explicit `format` selects the file.
- `mimeType` of the reply stays `null`; the codec's `media_type` is in the descriptor bytes.

## Fixtures Edited (ticket folder)

- `🧪️flow-e2e.jsonl`: the txt export now passes `format: "artifact:native"`.
- `🧪️flow-stdio-txt.jsonl`: after create, adds `artifact_open` and exports through `artifact:native` and `artifact:out`.

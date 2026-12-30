# 📄️ 413: inference guests read the bound artifact pack

Patch only, in no apply script. From the repository root:

```sh
patch -p1 -F0 -E --dry-run < '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-PROCEDURAL-WORKING-END-TO-END/generation3d-next/413-inference-pack.patch'
```

Drop `--dry-run` to apply.

g1-m20 moved `s.flow.flow.evaluation` and `s.procedural.generation3d.inference` to `inference_document_pack` (binding, request type, geometry request schema) on 23 December at 09:09. This patch holds only what is left:

- `s.process.process3d.preview`: the whole move from the `document` field to `inference_document_pack`.
- `s.flow.flow.evaluation`: `📥️request.json` still requires `document`, which the request type now refuses; the missing document gets its own code (`bound_flow`); tests and fixtures.
- `s.procedural.generation3d.inference`: named refusals for a missing and an undecodable document; the tests and the TypeScript oracle still state the old `document` field (the Rust tests do not compile without this).

Refusals: `artifact-inference.document-missing` (the code the job service already uses), `flow.evaluation.document`, `generation3d.geometry.document`, `process3d.preview.document`. Messages are English only; `ArtifactInferenceExecutionError` carries no locale.

Once applied, nothing uses `ArtifactDocumentPayload`: take out the 08:42 stopgap (`🔌️plugin/💡️inference/📄️document-payload` and its re-export). Not part of this patch.

No Rust has been compiled or run.

## Language of the refusal

`ArtifactInferenceExecutionError` carries a code and an English message, no locale. The user-facing text therefore has to be translated where it is shown, from the error code to en and de. The place: the MCP gateway's `inference_run` failure reply, `🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp/💡️inference/🏃️run-handler/🦀️.rs` (`failed`, about line 195), the only caller path found; a search of the browser ShellHost found no display of this error. Not done in 413.

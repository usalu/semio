# Find native generation candidate

`pdf-find-generation-candidate.rs` contains the exact proposed standalone Rust generation parser, checked increment and JSON payload encoder, plus direct tests. Its parser requires a nonzero, canonical ASCII decimal u64; the encoder accepts only that parser result so its interpolated characters cannot escape the JSON string. The guard checks the parsed generation before the candidate scan. This is candidate code and is not mounted product code.

`pdf-find-generation-native.cjs` compiles and runs those exact functions with the pinned Rust toolchain, then uses Node JSON.parse independently on the emitted payloads. Run after capacity is available:

```text
SEMIO_LANGUAGE=en SEMIO_REPO_SELF_REINSTALL=off SEMIO_MACHINE_STATE_DIRECTORY=/Users/ueli/Library/Caches/semio/state/3f08bbea repo capacity run --memory=256 -- /Users/ueli/.local/share/semio/node/v24.22.3/bin/node .🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PDF-ARTIFACT-EDITOR-WORKING-END-TO-END/pdf-find-generation-native.cjs
```

At 05:31 UTC capacity reported negative 1957 MB spare and three waiting requests, so no additional fixture was queued during Rel25. An earlier `repo tools exec --light rustc` still entered the Cargo gate and was cancelled before compiling. The Rust candidate has not yet been compiled or run. The independent JavaScript/SQLite candidate test described in PDF-FIND-GENERATION-CANDIDATE.md is separate and passed.

The real action serializer integration must accept exactly one `generation` entry of `DslValue::String`, run `FindGeneration::parse`, and return `PdfPageEdit { action: action.into(), payload: generation.payload() }` in a dedicated `continue-find` branch *before* the generic view branch in `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🎬️actions/🦀️.rs`. Do not use the generic text argument helper without first establishing its type and duplicate-field behavior. On ingress from the resulting JSON, extract a string and use the same parser; missing and malformed values cannot fall back to Set Query. A real PDF crate test must still exercise `edit_from_action`, not just the standalone candidate.

## Captured input window

Both retained editor and reader call the same `search_continuation` helper in `✏️editor/🫧️transient/🧵️work/🦀️.rs`, which targets controls kind `pdf.view`. In initial browser input, `🏛️ShellHost/📨️window-invocation/🟦️.ts::encodeWindowActionInvocation` puts the selected guest instance ID into the address and argument. `pdf-find-input-window.test.ts` executes that real encoder for editor- and reader-shaped sessions; two cases and 12 assertions passed for base `pdf.view` and an extra `find-2` instance. This proves wire construction, not guest admission.

In the Rust retained path, `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎮️command/📥️admission/🦀️.rs::prepare_context_metadata` captures the admitted metadata view as a lease. `🧵️instance/📨️dispatch/📥️staging/⌨️typed-command/🦀️.rs` takes that lease into `ArtifactOwnedToolJobContext.view_state` along with optional captured window configuration and transient snapshots. Before admission, that file compares captured window ID, kind, generation and revision against the roots. Those paths after the first are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`. Thus a retained step can inspect its captured input view and its active window when the action supplies one; this says nothing about whether later host completion reuses that view. It also does not prove a PDF command always has a nonempty window configuration snapshot.

The editor and reader both use app-transient Find state. Any design that routes an extra controls window independently must decide whether its query supersedes the shared state or gets a separately keyed state. A captured input window alone does not establish a safe delayed callback after close or in-place document replacement.

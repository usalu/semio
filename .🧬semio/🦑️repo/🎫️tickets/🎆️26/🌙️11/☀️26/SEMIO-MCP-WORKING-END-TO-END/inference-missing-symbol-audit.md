# Native Inference Missing Symbol Audit

The `qf3ff80` `cargo-artifacts-H2pQBF.log` reports four E0425 failures in `semio-os-mcp-tools-inference`. In the live crate root `🔭️inference-tools/🦀️.rs`, `jobs` is a sibling of `inference`; the latter imports a selected list of job names rather than all functions. `💡️inference/💼️jobs/🦀️.rs` defines public `retain_inference_result` and `retained_inference_result`, matching the compiler import suggestions. Their call sites are `📤️submit-and-guest-jobs/🦀️.rs` and `🛠️tools-and-resources/🦀️.rs` respectively.

Neither `guest_result_can_use_workspace_source` nor `guest_inference_source` has a Rust definition under the current MCP subtree. The only occurrences are their calls in `💡️inference/🏃️run-handler/🦀️.rs`. `🏃️run-handler/📥️result.rs` defines the completed run and carries an optional `semio_os_mcp_workspace::inference_facade::GuestInferenceSource`. The genuine workspace source type and result store are in `🏠️workspace/💡️inference-facade/retained-guest-results.rs`: exact service and plugin, declaration, document content stamp, and optional hub subject participate in equality; settlement is coupled to the registry winner. The older two-key global jobs map has distinct, weaker custody, so importing its functions alone does not establish this workspace source contract.

The result module tests preservation of an explicitly supplied source and rejects incomplete outcomes; workspace store tests cover declaration/source mismatch, workspace isolation, cancellation winner, and concurrent publication. These do not exercise constructing the source or deciding eligibility from the actual inference request. No production source was edited and no build was run.

## Workspace Reader

`inference_get` and named inference resources now use one workspace result reader after declaration selection. It checks for a candidate, binds the current document pair, reconstructs the source with the authentic declaration and workspace subject, and reads only an exact workspace match. Missing candidates and changed sources retain existing not-run responses; source observation failures propagate. The separate hub route is unchanged. The registry closure has no request cancellation context and the observation currently uses a root token.

The focused Bun guard failed against the original global reader and passed after the change (one test, six assertions). Existing workspace store tests cover source equality and winning completion; no full Rust build was run.

The reader review subsequently replaced the detached token with the active admission cancellation watch, coupled by a wakeable token bridge; a Rust test covers cancellation, generation reuse and watch retirement but has not been run. Both tool and resource use the existing ambiguity-rejecting selector before either guest or hub reads, and pass the selected plugin to hub resolution. The light reader guard passed after these changes (one test, eight assertions).

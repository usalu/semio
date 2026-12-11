# Layout Drop Original Status — 2026-12-10

The mounted canvas-drop command previously marked a newly created image link ready when it received only proxy_data_url. The link had no artifact reference, original hash or durable original; preflight therefore suppressed asset.missing even though the proxy was the only available data. The command now marks this case missing, retains the proxy for preview, and continues to mark an existing artifact reference ready. Preflight consumes the link state.

The neutral custody fixture covers no source, proxy only, artifact reference only, and both; the handler regression checks the actual created link and preserved proxy. AJV independently validated all four status cases. Test and fixture preceded the change. Rust execution was not run; a rustfmt request waited behind capacity and was cancelled.

Native artifact references carry artifact_kind and artifact_ref, but the Package original_request currently ignores those fields and requires a canonical BLAKE3 hash for any non-missing link. This change retains the prior ready state for native references and does not claim that they are a Package source; resolving them requires a real native artifact-to-original owner. A proxy alone cannot establish one.

Changed canvas-drop command, its unit test and custody.json.

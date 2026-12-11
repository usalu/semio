# Held Rust Lanes Audit

At the sampled state, Rust lane p631706 is recorded for Raster session a6h7ezv38k / agent 01a25aea, with 9.20 GB logical size; pfc52f8 is recorded for Raster session a27labybcpi / agent 01a25bc7, with 9.72 GB logical size. Both have empty live marker directories and interrupted build records, but explicit restart holds until 23:46:07 UTC on December 9 (00:46:07 CET on December 10). The recorded epoch milliseconds were 1796859967262 and 1796859967361, respectively. Those records do not establish active compilers or abandoned children. Lane q75f101 belongs to the default repo CLI and is small.

Repo leases status listed no Rust image holder in its registry at the sample. Capacity showed an active Cargo grant for PID 95317 and Raster command PID 57134. The unrelated stdio MCP service PID 42253 held a shared products image and artifact lease and was marked progressing; the sample does not establish abandonment.

No supported online cross-volume lane relocation was found. relayoutRepositoryPartitionIfQuiescentV1 requires a nonwaiting exclusive whole-partition lease and returns busy if held; in-place image growth also requires exclusive detach/attach. The online shared-lease kick returns previously freed blocks only, without relocating lanes or expanding the image. No signals or cleanup were issued.

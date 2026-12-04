# Process Dev Descriptor Admission Observation

Checked 2026-12-04 08:13:24 CET. The existing canonical launcher log recorded 19 admission hold observations for `semio_plugin_describe`; 3 reported calm Warden state. The calm samples (required MB, available MB, margin MB) were `[(4096, 4247, 2458), (4096, 4178, 2458), (4096, 4739, 2458)]`. The highest available amount was still 1815 MB below required plus margin. This is a genuine capacity hold in those samples, not evidence that the descriptor executable has failed. No admission threshold was changed and no duplicate build was started.

Two source digest mismatches were reported with `proof:announced`. As documented in the existing descriptor source witness integration audit, this is telemetry and does not establish a stale retained input or an inevitable retry. The final custody decision remains pending. The dev server and end-to-end startup are not verified by this observation.

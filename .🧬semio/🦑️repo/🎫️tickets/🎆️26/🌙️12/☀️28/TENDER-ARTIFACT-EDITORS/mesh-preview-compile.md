# Mesh preview receipt compile blocker

The WGPU staging library exported receipt types that were absent from the source and used a Rust 2024 let chain in a Rust 2021 crate. The receipt and progress modules now expose the acknowledgement outcomes and funded frame marker expected by the renderer and world model. They keep cancellation, sealing and committed presentation in the shared atomic progress word, reserve the preview alias namespace, and retain the existing per-handle allocation accounting.

The pinned nightly passed the locked staging library check. The staging test target remains blocked by unrelated missing raster and checkout fixtures and absent test dependency links in the root workspace's resolved graph. The ticket-local `check-mesh-preview-receipt.py` ran seven focused tests from the existing receipt and staging sources, including the neutral progress and frame marker fixtures. All seven passed.

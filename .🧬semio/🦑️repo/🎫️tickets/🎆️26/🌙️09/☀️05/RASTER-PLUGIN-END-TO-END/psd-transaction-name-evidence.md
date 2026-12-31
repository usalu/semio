# PSD transaction name component

The transaction module currently contains only a resumable, grant-funded exact name decoder. It retains partial strings for controlled retirement on cancellation. Neutral vectors cover ASCII, BMP UTF-16BE, surrogate pairs, and empty names. Node TextDecoder independently matched all three vectors. Rust compilation and the Rust tests have not run.

The private editable mutation transaction is not implemented: page custody and retirement, image payload assembly, layer placement, private mutation accumulation, final validation, and atomic handoff remain outstanding. The decoder is a component for that work, not evidence that the production import path works.

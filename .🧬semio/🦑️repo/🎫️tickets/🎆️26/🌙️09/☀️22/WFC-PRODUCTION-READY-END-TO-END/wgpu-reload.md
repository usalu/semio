# WGPU reload owner imports

`🎞️frame-worker/🟦️.ts` imports missing `🐚️plugin-bridge/🔌️plugin-module-loader/reload-proof.ts` and `🎞️frame-worker/plugin-reload.ts`. Both were absent locally and on g1-m17, g1-m21 and g1-m22. No matching exported implementation was found in the renderer; the retained planning snapshot did not contain the proof owner. The caller requires component proof before preparing a replacement, and an abort-safe staging lease. These authority and cleanup behaviors cannot be reconstructed safely from the caller alone. No source was changed.

Both owners subsequently appeared through concurrent work. Their authored focused Bun suites passed: 5 tests, 27 assertions, including failed component proof, cancellation before commit, generation change, and staging/commit order. No source was changed in this verification.

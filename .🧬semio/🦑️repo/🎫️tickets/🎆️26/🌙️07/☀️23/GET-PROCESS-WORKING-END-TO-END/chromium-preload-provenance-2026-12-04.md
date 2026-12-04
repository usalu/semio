# Chromium Preload Provenance

The Chromium acceptance runner captures the exact UTF-8 preload bytes and SHA-256 once, passes those bytes to the probe, checks the live preload against the capture at both publication gates, and rejects a missing or different probe receipt. The probe verifies the captured bytes before using their unchanged text as the browser initialization script.

`repo tools exec --light python -- <ticket>/test-chromium-preload.py` passed. The language-neutral fixture covers unchanged, changed, truncated, and invalid UTF-8 input; the test also rejects missing and mismatched receipts and compares Python SHA-256 against `@noble/hashes`. No browser or build job was started for this change.

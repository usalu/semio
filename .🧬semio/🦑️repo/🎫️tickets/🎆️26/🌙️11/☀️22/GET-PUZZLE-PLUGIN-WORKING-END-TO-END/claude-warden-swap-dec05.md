# Warden swap-free: full but idle swap is calm

Root cause: `swapDepthHostWardenV1` (warden/🟦️.ts) raised the `swap-free` line to its raw depth (danger below half a swap file) whenever the swap volume could not grow by one swap file, whatever the available memory, pressure or swap-out rate. On the host (swap ~100% full of cold pages, volume cannot grow) that is permanent danger via `deep.compressed===2`, holding workers and admissions.

Fix: free swap counts only while the kernel can need it. Raw depth applies when available < guard line, or (volume cannot grow AND (pressure != normal OR swap-out >= swapActiveMegabytesPerSecond)); otherwise guard depth below the resume line, else 0. Platform-neutral (the function consumes parsed Linux/macOS/Windows numbers), so all platforms behave the same. No policy value added (reuses swapActiveMegabytesPerSecond=64).

Files (warden dir): 🟦️.ts (logic + docstring), 🧬️schema/🔣️.json (swap-free texts en/de), 🧪️tests/🟦️.ts (unit rows replaced/added), 🧪️tests/🐍️.py (language-agnostic oracle), 🧪️tests/🧫️fixtures/🔣️.json (danger fixture now pressure warn; new calm fixture "swap-free stays calm on a full but idle swap").

Tests: repo test-file warden/🧪️tests/🟦️.ts: 80 pass, 0 fail. Typecheck: see result in the reply.

Reload: the warden compares hostWardenCodeDigestV1 (sha256 of HOST_WARDEN_SOURCES_V1 incl. 🟦️.ts and the schema) every codeCheckMilliseconds; on mismatch it ends itself (reason "code") and the next caller starts the new code. No manual restart needed.

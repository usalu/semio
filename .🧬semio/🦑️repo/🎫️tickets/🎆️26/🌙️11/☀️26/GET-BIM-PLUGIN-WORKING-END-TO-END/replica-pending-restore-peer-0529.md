# Replica pending-restore source recovery

Restored the live replica's missing pending-restores leaf from authorized peer g1-m01, SHA-256 `3823610993b94453b885b281073df0ac20d483c365ea904daec24bb420999227`. The leaf provides both live imports and has only Node built-in imports. A separate g1-m07 source was found with a different path-only record and completion interface; it was not mixed into this hash-bound implementation.

The isolated ticket fixture checks the recorded SHA-256 with Ajv, confirms the exact held file remains authorized, then changes its bytes and verifies the restore is refused. The cross-platform relative-import version passed in receipt `20261227T052928967Z-2668-3bmigl`. It uses only a temporary fixture root; no replica daemon or live replica store was touched.

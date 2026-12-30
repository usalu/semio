# Site promotion destination budget

Promotion passes explicit request limits through to installation and otherwise uses the schema host limits. The missing accounting was in the installer: only planned and retained managed payloads were counted, excluding the serialized receipt and unmanaged destination files. It now assesses the actual final tree before writes, including the existing receipt bytes when an unchanged publication leaves the receipt untouched. The root `.git` entry is excluded, and links or special files elsewhere are refused.

The language-neutral budget cases use Ajv and SQLite to validate fixture structure and independently compute totals. The focused Bun test additionally checks a real install that removes an old managed file and retains a nested unmanaged file at the inclusive final budget. Before the fix the two existing tests failed (run 20261229T120144746Z-68077-d9lxzz); after the fix all three pass, with 16 assertions (run 20261229T120255414Z-70906-jhkob2).

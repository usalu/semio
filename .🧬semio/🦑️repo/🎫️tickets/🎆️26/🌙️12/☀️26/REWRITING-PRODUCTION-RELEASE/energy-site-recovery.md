# Energy site recovery

The active Energy contribution references `🌐️site/🔣️.json`; it was missing in the live worktree, as in the retained cut reported by native graph failure `1eaf9c3b`. The retained cut was not modified. Authorized read-only fleet mesh reads returned byte-identical descriptor copies from g1-m01, g1-m02, g1-m15 and g1-m20. g1-m18 returned a different descriptor and was not used. The required SVG referenced by both icon and editor picture matched on g1-m01, g1-m02 and g1-m20. The matched pair was created exclusively, with SHA-256 verified before writing.

| File | SHA-256 |
| --- | --- |
| `🔣️.json` | `d6b43b81bb74d59acb6ff65fda1e64940a76a199df548d5058bd0f0dc3244b2b` |
| `emblem.svg` | `5f81d071c41c711810d4dbf38bbb3c9ea4c8325820560074545524fcda1d775a` |

The retained probe `🧪️energy-site-recovery.ts` passed through `repo tools exec --light bun` (run 20261228T051734957Z-72448-7q68no). It checks the contribution parser, repository JSON-schema validator, independent Ajv validation against the closed public-site schema, editor variant `energy`, absent/empty explicit site engine declaration, and SVG presence. An absent engine declaration does not mean all engines are omitted. No release build or browser test was run.

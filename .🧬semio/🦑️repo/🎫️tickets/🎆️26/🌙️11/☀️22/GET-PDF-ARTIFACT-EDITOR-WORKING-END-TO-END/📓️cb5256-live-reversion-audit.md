# cb5256 shared-worktree comparison

Two sequential passive reads found all nine requested live files byte-identical to ad07 and different from cb5256bd2501. The table shows SHA-256 prefixes, not a claim about who wrote the bytes. No concurrent additions remain in these nine current byte sequences relative to ad07. Other files and edits were not audited.

| Library-relative path | Live | cb5256 | ad07 |
| --- | --- | --- | --- |
| `🎛️commands/🛠️dev/📸️cut/🚪️entry/🟦️.ts` | `180fbcecd0ed8832` | `293c8f7d5d75796d` | `180fbcecd0ed8832` |
| `🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🟦️.ts` | `7f57f048446c27d3` | `11f4eb0a4146ad58` | `7f57f048446c27d3` |
| `🎛️commands/🛠️dev/📸️cut/🌱️bootstrap/🧬️schema/🔣️.json` | `bdd709f116f601cc` | `e1dac97b47b894cc` | `bdd709f116f601cc` |
| `🎛️commands/🛠️dev/📸️cut/🔗️dependencies/🟦️.ts` | `c9e06e7dc752b983` | `e1f2a35d4dcb7c73` | `c9e06e7dc752b983` |
| `🎛️commands/🛠️dev/📸️cut/🪟️overlay/🟦️.ts` | `18be79740629b7d2` | `468455b3e47fa058` | `18be79740629b7d2` |
| `🎛️commands/🛠️dev/📸️cut/🪟️overlay/📏️short/🟦️.ts` | `576b3a79fa793e91` | `2388e553fb99aa4b` | `576b3a79fa793e91` |
| `🏗️build/🚉️land/🪟️overlay/🟦️.ts` | `0e3f6527a57e7cdc` | `5c9765c5b1e329c2` | `0e3f6527a57e7cdc` |
| `⚡️caching/🚀️bootstrap/📦️dependencies/💾️storage/🟦️.ts` | `ef22c8d3d71094a0` | `b5fcd716263b8824` | `ef22c8d3d71094a0` |
| `🎛️commands/🛠️dev/📖️texts/🔣️.json` | `65bdb6cc07ee636a` | `4cedd61d3bc3fc0a` | `65bdb6cc07ee636a` |

The cb-only changes in the first seven files and texts include the held-runtime bootstrap and captured dependency frame, original-workspace admission, owned external dependency copying, relocation-aware Land bindings, capacity accounting and associated refusal texts. The cb-only dependency-storage changes also contain the more recent selected-machine-state transition: `priorCheckoutDependencyGenerationV1` and `acquirePriorCheckoutDependencyBindingsV1` require old checkout binding ownership, lease and ready receipt before replacement. Thus the missing cb bytes are not solely the earlier PDF runtime changes; they include later transition work. This comparison does not establish authorship, completeness of cb relative to any later work, or permission to replace a shared file.

No source, product, process, claim, or snapshot was changed. The separately running frozen cb implementation is not altered by the live-file observation.

# Shipped-root byte-tree source recovery

Live `👷️worker/🫧️shipped-roots/🟦️.ts:3` imported absent `📡️replication/🎮️mutation/🗃️byte-reference/🟦️.ts`. A separate live `🧱️byte-reference` has a different byte-tree API and no `ByteTreeJob`, so its presence required further ownership evidence.

Authenticated g1-m10, g1-m22 and g1-m03 returned matching `🗃️` bytes, 3,944 bytes, SHA-256 `e9bf5e7bf0aa94a0fc4a0fd47a16cbbb62d5b8c500b3ec2479d95f786eb3ec94` (runs `20261227T093757814Z-67709-gkzphn`, `20261227T093757789Z-67710-6ogarc`, `20261227T093757865Z-67708-ay8efj`). Each of those peers also has the exact live `🧱️` file and exact live shipped-roots consumer, including its import and use of `ByteTreeJob` (runs `20261227T093840602Z-69671-lry212`, `20261227T093840607Z-69673-bl75s1`, `20261227T093840605Z-69672-7g0ndq`). This confirms coexistence in those authored sources; it does not assert the formats are interchangeable.

All three payloads were independently verified and compared before exclusive creation (`20261227T093907910Z-70542-vc15cc`). The direct shipped-roots import passes (`20261227T093913799Z-70703-v3z3fq`). Two existing focused fixture tests passed with 15 assertions, independently checking BLAKE3 and corruption refusal (`20261227T093936009Z-71349-32sju0`); the large actual-font test was filtered. No build was started.

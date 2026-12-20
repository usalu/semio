# Funded Retirement Source Audit

The live native cleanup command loads the funded retirement owner, intent owner and schema before native opening or retirement effects. The intent source and parent schema were absent locally. The Darwin compiler funded retirement source was also absent. Direct replica-lost paths did not contain these files.

Read-only mesh calls to g1-m02 and g1-m21 returned identical bytes for all three paths. The original command output records are `20261220T143617343Z-40189-4rzp20` and `20261220T143617343Z-40190-0l3ro4`.

| Source | Bytes | SHA-256 |
| --- | ---: | --- |
| `🪦️funded-retirement/🔣️schema.json` | 2677 | `90a918d9b1f0b2cc0e3b6154de9ded51a1afa46f06426a3d970c605c5e3bb609` |
| `🪦️funded-retirement/📓️intent/🟦️.ts` | 10602 | `55471ceda2ba6634061a9a464c32a917da7a7c4422f03c8825d0494960f3b6f4` |
| `♻️retire/⚓️funded.ts` | 4896 | `4d6d22ee2c893fdd67b92aa351e345fd7f3c00e074032e4d34ee21adc042de7b` |

The intent owner imports its own `📓️intent/🔣️schema.json`, its parent schema, the native storage and claim schemas, the descriptor and schema validators, the durability owner and parent funded-retirement owner. The compiler source imports the native lease, storage and birth owners, cache store and budget owners, compiler substrate and receipt, sibling identity, and boot recovery identity owners. These transitive imports require verification against the local tree when restoring the sources.

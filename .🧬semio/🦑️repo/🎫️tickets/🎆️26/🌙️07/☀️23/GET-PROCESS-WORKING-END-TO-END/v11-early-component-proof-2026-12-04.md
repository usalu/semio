# V11 early component dependency verification

I ran the same dependency-content verifier used by the V11 publisher on the three already-linked isolated artifacts. It matched their build-start markers to the closed held snapshot and consistent receipt, parsed the exact first-rule output target, hashed every normalized authored dependency against the manifest, and independently hashed each artifact. All three commands exited zero and reported no exclusions, aliases, or errors.

| Component | Distinct dep-info entries | Normalized authored files verified |
| --- | ---: | ---: |
| Process | 10,852 | 7,905 |
| Robotic | 4,862 | 4,305 |
| Wood | 4,862 | 4,305 |

The initial path checks counted distinct dep-info spellings. Multiple spellings can normalize to the same dependency. These early results are separate from the publisher’s canonical five-component receipts and do not release custody. Concrete and Metal, the complete group proof, activation, and runtime verification are still pending.

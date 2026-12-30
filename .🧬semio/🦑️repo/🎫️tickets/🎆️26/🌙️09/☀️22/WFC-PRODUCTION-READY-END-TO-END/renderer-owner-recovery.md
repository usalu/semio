# Renderer owner recovery

Preflight `20261227T024205275Z-40011-d2z7pc` identified three missing production modules. They were restored exclusively from g1-m11 with verified SHA-256: component preview `f22e9f8e54c612cb8a0ce2dde7b7c088c1a49fedc2246769ec288c8e0ab08f71`, mode tools `4480950ba6b896d730ca20657c3dbd03a44c6dd298ecc1f07862ddd566d5eea2`, staged replacement `b41755f20066cf2016a4db56ab62f19e50b28e377b4e15946526bcd2214d3fbe`. The retirement lockstep fixture was recovered from g1-m11 and staged-replacement fixture from g1-m22, both verified against peer hashes.

An isolated browser-target Bun link of all three production modules passed (`20261227T024549294Z-67349-kl59mt`). A direct Vitest invocation did not reach tests promptly and was cancelled; behavioral fixture validation remains outstanding. No full build was run.

An exact two-file Vitest configuration subsequently ran the retirement and candidate callbacks under jsdom: 2 files, 38 tests passed (`20261227T024709170Z-76809-0h1kyi`). The temporary generated configuration was removed.

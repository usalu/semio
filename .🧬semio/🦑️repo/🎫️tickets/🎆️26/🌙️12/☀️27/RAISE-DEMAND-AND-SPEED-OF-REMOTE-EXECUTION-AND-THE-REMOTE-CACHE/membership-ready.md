# Package lists: ready to land (28 December, 00:10)

**Stage: `~/.local/share/semio/rce-membership-check-stage`** (12 files), exactly the sum of, in this order: `membership-two-owners-stage`, `membership-absent-stays-stage`, `membership-private-manifest-stage`. Land it as one, or the three in this order.

- Type check: exit 0, no new error (5 old).
- Tests: 16 files through `repo stage test`. 15 green (`ownership`: executed 6, passed 6, 11 minutes). `🪶️lock-only` 3 red of 4: the same three on live (own comparison in scratch, made-up home).
- The two outstanding repeats are green: `🔬️checkout-test` 62 of 62, `🧊️cooldown` 14 of 14.

| File | base | new |
|---|---|---|
| `🗂️workspaces/📖️texts/🔣️.json` | 30f5e6c05643 | da947555a765 |
| `🗂️workspaces/🦀️cargo/🟦️.ts` | 59cf5f2bd754 | 5e0b545c6a26 |
| `🗂️workspaces/🦀️cargo/🧪️tests/🧫️fixtures/🧭️membership/🔣️.json` | 9e7b273fb565 | a54f862a43af |
| `🗂️workspaces/🦀️cargo/🧭️membership/🟦️.ts` | 2397e1b6c6aa | 12152849bc3e |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/👯️two-owners.json` | new file | 8e1e2efaf5b7 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🛬️not-arrived/🔣️.json` | new file | 94df68e06c07 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🛬️not-arrived/🟦️.ts` | new file | 1f88d16069a4 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🟦️.ts` | 6105a91b2a64 | 5cbeb6073145 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🧫️fixtures/🔣️.json` | c90f478fade2 | c5f7068659d5 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🫴️named-workspace/🔣️.json` | new file | e0b86cf7ebaa |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧪️tests/🫴️named-workspace/🟦️.ts` | new file | 97badc7bfb54 |
| `🗂️workspaces/🦀️cargo/🧭️membership/🧬️schema/🔣️.json` | 31396d38aec6 | 0ede2e6a6af5 |

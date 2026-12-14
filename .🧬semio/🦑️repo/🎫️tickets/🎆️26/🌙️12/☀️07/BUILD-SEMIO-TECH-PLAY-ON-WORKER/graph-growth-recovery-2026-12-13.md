# Graph Growth Recovery and Progress Retention

The original authenticated no-retirement Graph grow route was reconciled from the previously verified lost source while preserving the newer CLI platform statfs implementation. No growth, mount, collection, or live storage mutation was performed.

| Owner | Checked preimage SHA-256 | Reconciled SHA-256 |
| --- | --- | --- |
| Bootstrap CLI schema | f8fa1e094c9fd277e4fb8fcea595067431a6ee4f2d17ad46288ff16dd44b36fc | 8075dc2e6416984a11830ff70fb857ae98307a528f8efdc56dfefaa3f3ad9ec1 |
| Bootstrap CLI | 09b27e119ac599237121862141bd14a4779b97f8103a54902b61f8808a69cb19 | febaa7e3bc00accf0762c7a189d481ec755b4f743923ee416579c9720225bb59 |
| Reset project | c496b10d2667ecb4bb7e075c51ed064188f5c4a0edd234c741566e8aab29d1fb | 30a38f626cca815b506beb59bdcba4af4466708a3d26b98ddffeb37e0ab65b49 |
| Reset script | a76b4829115caeb312583b7a13c972ba067d699d38e40b10fd80004202c6fe89 | 2464a8fff04a51f6cd4d96d82812da88b04518555c4922ebf86b346c2bdf6a42 |

The exact Graph target keeps Original authority and measures under shared custody, releases shared custody, then requests the existing exclusive grow operation. The isolated pre-edit test run 20261213T221033620Z-9136-gq51vf failed three tests; after reconciliation run 20261213T221110222Z-9476-txx0e7 passed all three tests and 71 assertions, including authority and lease ordering. The pure planner run 20261213T220828383Z-7568-1zfw6l selected growth from 6 GiB to 9,662,627,840 bytes given then-current measured headroom; actual execution still requires all existing lease and platform checks.

The active Graph progress scope is governed by owner-checkpoint schema: 256 ring slots, maximum 128 MiB each. The 10% capacity retention budget, capped at 4 GiB, governs other scopes only. A successful current-scope publication carries still-current records and deletes wholly superseded packs; when headroom refuses publication that compaction does not run. Separate collection of a currently held scope is not established by this audit. Preserve active packs and use the authenticated grow route only after its custody requirements are satisfied.

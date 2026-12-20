# Job Observed Receiving Source Recovery

The active Job context mounts `🛬️observed/🦀️.rs`, which was absent locally. The package source resolves to the context root; the empty `🧱️step/🦀️.rs` is not that package source. DIN4108 evaluation work uses the observed API and it must not be deleted or stubbed.

The verified promoted repository binary read the coherent current owner from g1-m07. The peer context root matched the live root byte-for-byte, and both absent files were created exclusively after byte-count and SHA-256 verification: the observed owner is 12,632 bytes (`3210d6f9df9835a4edb342fee361b5420a613c7dfbcc22d0960f7441c72cca6c`) and its child is 7,871 bytes (`15622b6646c1fc06a672221af4d5ddc2b41738b78e4787c58c2b85e68ba3451c`). The child `issuer-cases.json` was recovered identically from three peers. Recovery runs: 20261220T054821478Z-3849-nfndo7, 20261220T054903531Z-5326-z2jgj2 and 20261220T054959923Z-7094-z5kay8.

The owner’s two remaining test inputs were absent on eight queried peers. Their existing Rust callers fully specify six refusal cases and four child/observation combinations, so neutral schema-backed fixtures were authored. The persistent Ajv and SQLite oracle passed 1 test with 12 assertions (run 20261220T055138427Z-11067-0e2e7z). This is not a Rust compile or native test verdict; the managed replay is owned separately.

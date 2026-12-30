# Shell Hub test fixture custody

The WGPU Shell identity-and-types Rust tests now include `🧪️tests/guest.json` and `🧪️tests/owner.json` from their existing test owner. These files are byte-for-byte copies of `hub-guest-identity-cases.json` and `hub-owner-cases.json`, respectively, in the historical SEMIO-MCP-WORKING-END-TO-END ticket; those historical fixtures and notes were preserved.

- Guest SHA-256: `a236a47aa54ece88c8ab65fd622b873276f3ab02029b318880ae00c2f2e3f9b9`.
- Owner SHA-256: `4dec5142254c7d5f53efcdfdff50c2b742770c8a4c6d209a130a4e836120de94`.
- Each absolute fixture path is 252 UTF-8 bytes in this workspace; each include occurs once and resolves to its fixture.
- The historical SQLite oracle passed all five guest and five owner cases. A separate SQLite evaluation against the new copies also passed all ten expectations.
- Rust compilation and Rust tests were not run; this change only relocates fixture inputs and updates the two `include_str!` paths.

# AI account observations

The dashboard uses the worker status account publication for fleet sign-in state and pseudonymous account fingerprints. On a local dashboard host, Codex's documented app-server supplies sign-in state, ChatGPT plan, quota windows, their current utilization, scheduled resets, and the number of earned reset credits when reported. The reset count is account-level. It gives no individual window eligibility. Codex reads account details with token refresh disabled in the account request. The provider client performs any authenticated quota service request itself. The dashboard reads neither credential files nor environment values containing secrets. It discards raw provider replies after projecting the recognized fields.

Claude Code exposes sign-in state and the subscription type through its documented status command. Its usage view is interactive. Antigravity's dedicated quota command exposes remaining fractions and scheduled resets per model group and window. The dashboard converts those fractions to utilization and the UTC timestamps to epoch milliseconds. Other installed CLIs can be reported with the sign-in and identity fields available through the fleet publication. When a provider has no supported observation for a field, clients receive null or an empty list. No inference requests, sign-in commands or quota mutations are used.

- Codex app-server account and rate-limit protocol. [Codex App Server](https://learn.chatgpt.com/docs/app-server)
- Claude Code authentication status semantics. [Claude Code CLI reference](https://code.claude.com/docs/en/cli-reference)
- Antigravity's dedicated read-only quota command. [Google Antigravity CLI reference](https://antigravity.google/docs/cli/reference/)
- Antigravity command reply sample. [PhoneBox issue 1683](https://github.com/ersinkoc/phonebox/issues/1683)

The five Rust host tests passed in the isolated native harness and AJV validated the three account rows against the dashboard schema. The Antigravity fixture also has a JavaScript reference for the fraction and timestamp conversions. The repository test wrapper rejected its own test policy before running any tests on the promoted CLI snapshot.

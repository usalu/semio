# Fleet Hostname Help Scope

`repo fleet hostname apply` accepts the literal action and global language selection. The Fleet command delegates to the interactive hostname owner after accepting that argument shape. That owner prints the plan, requires a terminal and asks for affirmative consent before handing off to the tool. The authored help row previously inherited the Fleet parent’s options for status, collection and execution. This advertised options such as `--json` whose presence instead led to usage failure.

The authored operation catalog now declares an empty local option list. English and German help retain the hostname action example, warning and confirmation wording. Both compact projections and the two selected language snapshots were regenerated from the authored catalog. The language-neutral scoped fixture requires the hostname example and excludes sibling examples. Native and Bun rendering also exercise neighboring Fleet status and mesh pages in both languages.

| Repo run | Evidence |
| --- | --- |
| `20261217T081454297Z-46482-6j2523` | Red scoped fixture. Expected the empty list and received an inherited scope. |
| `20261217T081649643Z-48132-y26k9b` | Exact compiled Rust help and independent Bun renderer matched six EN/DE snapshots and both compact catalogs under a 256 MB grant. |
| `20261217T081720159Z-48632-suhk5b` | Two focused Bun tests passed. The scoping regression and fake terminal/consent test exercised rejection of `--yes` and delegated only after confirmation. |

No actual hostname operation was launched. The retained-archive proof exercised source-native help and generated projections. Installed artifacts were left in their existing generation.

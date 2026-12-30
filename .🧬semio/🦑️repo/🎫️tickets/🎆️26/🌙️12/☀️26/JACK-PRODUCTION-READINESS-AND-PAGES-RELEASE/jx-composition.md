# jx stage composition

`🗑️generated/jx` is the cumulative successor to `ju` and `jw`. It contains 49 files, including the exact `jw` Trinity Vite configuration in place of `ju`'s version and the new cold-Vite regression. Every other `ju` file remains byte-identical. The replacement keeps `ju`'s local inventory projection, local catalog module, browser entry and configuration options while changing inventory initialization for the cold local mode.

All 36 distinct recorded bases matched live, and the three `ju` deletions remain declared. The composition checked input manifests, file lists and file hashes before and after copying, checked new files absent from live, and verified every output byte. The longest absolute path is 249 characters. Neither input stage was modified.

The subsequent held Repo overlay matched all 49 staged files and three deletions. The Bun loader test deliberately rejects imports of the ordinary inventory and generated catalog. The older `ju` local branch hit that rejection. On `jx`, the cold local config loaded with the guard active, ordinary mode loaded without the guard, and the guard explicitly refused ordinary mode. Repo runs `20261228T035229324Z-93511-ai2m2e`, `20261228T035229331Z-93512-on0kbo` and `20261228T035229324Z-93513-qau2bh` passed. This exercises the configuration module import in Bun. The actual configured Vite build still needs the held release artifacts.

Formal Repo testing of the cold regression and Jack boot passed all three tests with 17 assertions in `20261228T035126552Z-90301-0jmf9p`. The pinned `--plan jx` drops the same 23 predecessor writes and retains 26 writes and three deletions, with a 249-character maximum. `--write jy jx` is held until the predecessor's exact landing. [Successor rebase](successor-rebase.md)

The actual distribution owner also imported from the same overlay in `20261228T035418485Z-98949-3qs3x4`. Its site reader resolved the physical Jack declaration to preview route `try`, an empty Hub URL, static host mode and the four declared shell omissions.

The full focused overlay run passed 59 tests with 171 assertions in `20261228T035446663Z-235-0cjx16`. These checks cover release composition, publication, Flow producer selection, browser capability birth, Trinity's bound local catalog and the cold Vite import regression.

Manifest SHA-256: `ju` `2da7e4ceca2c0e1e35bb74748bb04de2e09948a19560c5d3b413cff4f306a098`; `jw` `eacb478a339b3556e3d3cc3e0fa978de12700e8a6d11c1f6d32d14dbabee7ac8`; `jx` `15b8d9006ac06ec410eda28356717998c27df3d4a86f94315fbbcf8684eb7602`. The replacement configuration hash is `a9c588ac1b01cc52377ed8d025ed1458c242f872b4022fa5e8cc55057f53f5d6`. No overlay, test or build was started for `jx`; local and ordinary Vite config imports remain to be verified.

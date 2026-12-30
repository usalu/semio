# Lowpoly workspace source restoration

Descriptor cut `59b30c14b7da` reported Hub lockfile refresh could not load the lowpoly commands media path. The captured and live parent manifests had identical SHA-256 `173d4a61a0f356eb361dd724df031f3389f0bf3340d0ec6a6603deee6fef9938`; their Hub lockfiles were identical SHA-256 `3311c9c70c56f273280ad6d7109277239f439f6992557c905936343acb97e95c` and contained the media package. The missing files are authored source, not a reason to remove the dependency or modify the lock.

Read-only fleet mesh checks found matching authored bytes on g1-m20 and g1-server; each was restored locally only while absent, using exclusive create and SHA-256 verification:

- Commands media manifest: `876b98ef584a65c4a3b4e15e1b8fe47137406d1c479533db88a77d977c5ea9c2`.
- Commands paint manifest: `87d0e599e23c01a8d280eae1c37e320d2f82816611dfa7aaec227a773bde8e28`.
- Commands dispatch manifest: `ccfc1eb0274c19279a33ada8edfbc21269a9d9b06456bc573aaad01c4cdbfb3d`.
- Commands dispatch source: `11437446ef14884ebae148cc92a846e94ba8ed11732762964cf18df0abf67a25`.

Bun's TOML parser verified the three package names and their Hub lock entries. A read-only census of every path dependency declared by the lowpoly workspace, including each explicit library path, found no missing manifest or source (run 20261227T120712448Z-87479-xhb6ee). This does not establish that the wider Hub graph is complete or that the already-captured cut has changed. No build was run.

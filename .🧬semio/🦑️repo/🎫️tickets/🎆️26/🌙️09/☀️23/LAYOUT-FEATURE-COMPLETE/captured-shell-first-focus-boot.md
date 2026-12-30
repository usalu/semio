# Captured ShellHost first-focus startup

A per-file TypeScript transpilation and Babel lexical-scope scan covered 270 captured ShellHost source modules in `d50cda32054e`. It identified two confirmed undeclared runtime bindings. The Browser Store `localDataDir` finding is covered in the [first boot report](captured-shell-browser-store-boot.md). The other was `previous` in the session layout-seeding effect.

The real `seededFocusedProgramKeyRef` starts with an empty string. First mounting a primary session with no saved spawned layout reached an undeclared `previous` read. The correction takes the prior value before updating the ref. First mounting records the key and keeps the supplied layout. Repeated focus is a no-op, and later changes can seed or restore the right layout.

Repository-relative path

```text
🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🛫️spawned-session/🔸️update-space-panel/🟦️.ts
```

| Before SHA-256 | After SHA-256 | After bytes |
|---|---|---:|
| `6a2fe39ca1dbf4d21d32880948db0aa0a3b01fc49e5717ea80d3c4d14995058a` | `5acdcee8c38ffc8ec675cb22c406af29b1287e6ff7289216010410f71f1dfa62` | 11387 |

The live file has the same after digest as the reviewed retained projection. The [neutral witness](shell-first-focus-fixture.json) drives the extracted real effect through the independent JavaScript VM. It reproduces the captured first-mount exception and verifies the patched first-mount, repeated-key, changed-key and restored-layout branches. Both persisted focused tests passed in run `20261227T082645005Z-91339-4b7jsi`. The 270-module scan completed in run `20261227T082444674Z-82924-vvmsox`. No browser was started.

# 🚧️ Native publish gate

Stage `~/.local/share/semio/native-publish-gate-stage`, on live, not landed. Paths below `🧰️framework/🛍️products/🦑️repo/🔨️modules`.

## Files

| File | What | sha256 |
|---|---|---|
| `📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts` | new: the publish verdict and the refusals | `45c26e557be48ca2bab948ab6cf1e0d0729e8d189dc725ef2028dcd8e12753a1` |
| `…/📤️publication/🧬️schema/🔣️.json` | new: names, codes, texts | `2b997242ddf2b61de22dbc995c31dc0d8b26c0432f4ceeb53499c9ba70d6d216` |
| `…/📤️publication/🧪️vectors.json` | new: 12 verdicts, 9 runs | `fa6f5beae1b1963ada8ee4f36efe232c86b580674f4c6cb5e521ff40f1058a7a` |
| `…/📤️publication/🐍️.py` | new: oracle | `9b212a68c387db921f48879abf70e7b78cb55271726c4022142f0c6b91dac5fa` |
| `…/📤️publication/🧪️tests/🟦️.ts` | new: 33 cases | `52871198042299b626dce92fa8e9db06dee06efdb1db62e69dd07cc4fb4be329` |
| `…/📤️publication/🧪️tests/🧫️released.ts` | new: released hold file for fixtures | `d1b66dd462ee18ff873d4733fd108a27ae326771b0d111269e52c7eb1ba37390` |
| `💻️client/🔌️mcp/📥️installation/🟦️.ts` | gate in the daemon-binary publication; automatic install refused at the entry | `3cd74cf0022d9f1cf607b65e246ce15a1c6b1e55b8467aa8c800dc9c29feee45` |
| `💻️client/🔌️mcp/🟦️.ts` | the same refusal before the build | `d2fd2fd75886d2928cc824e53fdbc0166deb110009dfce798be2958fc9882f16` |
| `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` | gate in `publishGreenRepoReleaseV1`, outcome `held` | `78e16865ce843f3d583ccc034deeeac37cee9a33c2d8b35dba2e237730104eb7` |
| `…/📥️installation/🧪️tests/🏛️release-origin.test.ts` | fixture releases the holds | `62cf1ad6f275bcd1c2a6e7f389dbb13f367b7db049f79461354879775a708f5c` |
| `…/📥️installation/🧪️tests/🚚️local-stage.test.ts` | same | `fa4b15b8a01443a50b33a2dc73a7d7ef2615a5b9a7b847896b0e4f846a7cb849` |
| `…/🟢️green/🧪️tests/🟦️.ts` | same | `bcd0bdef2c26cd52e861e7b3d2dcbd1b6ea3ad30f94a01e14669af88755f1c04` |
| `…/🟢️green/🧪️tests/🩹️recovery-wiring.test.ts` | same | `c74b519d6c2b0f3017f303df4c36a49b800140ae57fc6d0ce866da96e972de42` |
| `…/🟢️green/🧪️tests/🛂️trust.test.ts` | same | `a1a4ec8352818e130bb80e45ac602f182c5f60194deb40f9668f3117d23223a5` |

## Refusals as printed

`<checkout>` stands for the checkout root. One language with `SEMIO_LANGUAGE=en|de`; without it one line, `English / German`.

```
[repo] Native publication refused: hold native (held), self-reinstall (held); release it in <checkout>/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/✋️holds/🔣️holds.json
[repo] Native Veröffentlichung verweigert: Sperre native (held), self-reinstall (held); Freigabe in <checkout>/…/✋️holds/🔣️holds.json
[repo] Automatic native install refused before the build: hold native (held), self-reinstall (held); release it in <checkout>/…/✋️holds/🔣️holds.json
[repo] Automatische native Installation vor dem Bauen verweigert: Sperre native (held), self-reinstall (held); Freigabe in <checkout>/…/✋️holds/🔣️holds.json
[repo] The background self-reinstall publishes no native binary
[repo] Die automatische Neuinstallation im Hintergrund veröffentlicht keine native Binärdatei
```

The hub's own `machine.json` with the live hold file gives exactly the first two pairs (read from copies).

## Manual `repo run repo-mcp:install` on the hub while held

1. `repo-mcp:build`: install source unset, so not automatic; it builds. **The build still offers its artifacts to the shared build cache** (see second stage).
2. `InstallScript`: the entry check passes (not `heal`); probes; local activation of the generation and PATH.
3. `requireGreenPublicationV1` → `publishGreenRepoReleaseV1` → one refusal line, `{published:false,outcome:"held"}`, nothing written. It returns: its second line is `if(result.outcome!=="refused")return;`. Case: "an install of a held server goes on".
4. `stageNativeDaemonAfterInstallV1`: a fleet machine never stages its own build.
5. `publishNativeAfterInstallV1`: refusal line, `false`, nothing under `v1/native`.
6. Graph service start. `PublishingInstallScript` calls the green publication once more: the same refusal. Exit 0.

Nothing reaches `v1/native` or `v1/fleet/green`: the cases compare the whole stand-in store before and after. The steps are proven function by function; no end-to-end install was run.

## Test results

Run directly in a scratch copy of the needed modules (Bun 1.4.2, temporary HOME, stand-in stores and binaries, `SEMIO_REPO_SELF_REINSTALL=off`).

| Test file | Result | Exit |
|---|---|---|
| publication (new), stage | 33 pass, 0 fail | 0 |
| publication (new), **live code** (32 cases then) | 21 pass, 11 fail | 1 |
| `publish-native.test.ts` | 1 / 0 | 0 |
| `🏛️release-origin.test.ts` | 6 / 0 | 0 |
| `🚚️local-stage.test.ts` | 2 / 0 | 0 |
| `🩹️recovery-wiring.test.ts` | 3 / 0 | 0 |
| `🛂️trust.test.ts` | 5 / 0 | 0 |
| `🟢️green/🧪️tests/🟦️.ts` | **40 pass, 2 fail** | 1 |

The two failures (adoption with `adopt`, "1 contract file(s) differ") also occur with the live code and the unchanged live test in the same scratch copy. Not established whether they fail in a full overlay.

change-sets tool check over the stage: **passed, exit 0** (13 files; it listed one missing target in the wgpu server script, which the stage does not touch). Three-way merge with `b7-source-stage` of `📥️installation/🟦️.ts`: exit 0; `📜️script.ts` is not touched. The new tests fall under the existing `✋️holds` suite tree.

## Publishing or approving paths this stage cannot gate

| Path | Where | Reads a hold? |
|---|---|---|
| command `promote` of the boot program (direct command line) | `🥾️entry/🟨️.mjs:1724` → `promoteNativeV1` :1143 | **no** |
| `publishNativeV1` (no command-line verb; callable by import) | `🥾️entry/🟨️.mjs:1228` | **no**; its only caller is the gated TypeScript one |
| dwell promotion by the boot program | `🥾️entry/🟨️.mjs:861` → :1132, check :858 | `native` only |
| dwell promotion by the native daemon | `🏃️daemon/🛟️supervise/🦀️.rs:370-376` → `📤️publication/🦀️.rs:224` | `native` only |
| Rust `publish` :296, `publish_bootstrap` :254, `promote` :117 | `🔄️native/📤️publication/🦀️.rs` | no; no caller outside tests found for `publish` |
| background reinstall start | `📚️library/🏗️build/⌨️command/🛂️admission/🔁️reinstall/🦀️.rs` `enabled` :62, `route` :95, `start` :148 | **no**, only `SEMIO_REPO_SELF_REINSTALL` |

The `self-reinstall` hold reaches the native program only where a caller sets that variable (`✋️holds/🟦️.ts` 99 and 111: spawns of the sidecar and ready roles). A `repo` started by a person, a session or the MCP on a held machine still starts the background flight; with this stage its install is refused before the build. A gate for `promote` and `publishNativeV1` belongs in `🥾️entry/🟨️.mjs`.

## Second stage

- **Shared build cache:** `shareBuiltArtifactsV1` still writes a built `repo` into the fleet store (`💻️client/🔌️mcp/🟦️.ts`, `🔨️build/📦️release/🟦️.ts:389`, `📦️release/🔏️signed/🟦️.ts:48,55`). No promotion marker and no green receipt come with it.
- **Green heal:** a held release server can still claim a heal; its install is then refused with exit 0, so the watcher records a failed heal (blocker, back-off). Gate `eligible` in `🚦️ready/🩹️green-heal/🔌️real`.
- `🚦️ready/🟦️.ts:1116` asks only for the stage name.

## Before landing

`repo` commands I ran earlier in this session, before this order (`land --help`, `land checkout`, `stage … --help`), ran without `SEMIO_REPO_SELF_REINSTALL=off`. I did not check whether one of them started a background reinstall. Land with the variable set.

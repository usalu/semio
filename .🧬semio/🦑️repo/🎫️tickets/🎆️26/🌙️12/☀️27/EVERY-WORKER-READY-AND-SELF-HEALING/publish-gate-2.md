# Publish gate, follow-ups

`M = 🧰️framework/🛍️products/🦑️repo/🔨️modules`. Two stages below `~/.local/share/semio`, both based on live as of this report, neither landed. Nothing was published, approved, sealed or installed.

## Landing B restarts every machine's replica daemon once

- B raises `bootVersionV1` from 57 to 58 (`M/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs`). This is the only value to raise.
- **Without the raise** B would never take effect: `installV1` answers `refused-same-version` for a changed program of the same version, the installed one stays, and every maintenance logs the refusal.
- **With it (as staged):** every machine whose checkout receives the file installs boot 58 by itself. The native daemon runs `install` from the live checkout 30 s after its start and then hourly (`entry_first`, `entry_every`), the script daemon at start and hourly. The boot channel does the same from a pinned snapshot with a higher version. The new program must pass its self-test first (`boot-self-test-ok 58` here, on the hub only).
- Within about 60 s of the install the boot stage sees the newer program, stops its daemon and exits 75 to start again from it. So **each machine, the hub included, gets one boot and daemon restart, within about an hour of receiving the file**, not at a time anyone chooses.
- No native binary is published, approved or replaced by this. The boot cycle still adopts a published binary only where `native` is released, and the live hold file releases nothing.
- **B alone does not close the running daemons' gap.** The installed native program keeps its old dwell promotion, which asks `native` only, until a next native program is published and adopted. The boot program part (the `promote` verb, `publishNativeV1`, the script daemon's dwell promotion) takes effect with boot 58.
- B changes Rust sources, so installed `repo` binaries will count as older than the tree. Held machines refuse the automatic install before the build (live gate). I did not check which command digests change.

## Stage A: `publish-gate-2-stage`

1. `publishGreenRepoReleaseV1`: no named checkout is `held` when a fleet store is configured, with one line in English and German. Without a store the outcome stays `unfleeted`.
2. The heal watcher's `eligible` asks `publicationHoldReasonV1` (new, in `✋️holds/📤️publication`): a held group server is "not eligible", claims nothing and writes nothing into the store.

Open: `eligible` only stops new claims. A heal already running when a hold is set still ends as a failed heal.

| File (below `M`) | sha256 |
|---|---|
| `💻️client/🔌️mcp/🔨️build/🟢️green/🟦️.ts` | `04dfa8a12977d757ad2780c4fb1bdcee6b23e586f9611ac00c5c610445114df8` |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🔌️real/🟦️.ts` | `ee634beb9a0a09ac449b87a470aecacc9cb486e73b4dff1a5717ffe785794c01` |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🧪️vectors.json` | `ac77a6fa967d1e39cf73de2dc7a7ee8727a2a0d97c5e6af799e4a5de3957fd41` |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🐍️.py` | `5d04d178fe4dcf83d58af2939d41b0053d958e1b4e619b024542f20a3f32e2fe` |
| `📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal/🧪️tests/🟦️.ts` | `78c428270b105fdd1d7a1d16e9fecaf9cff9cfb4f492bcfb624c6f936e88d4b4` |
| `📚️library/🏗️build/✋️holds/📤️publication/🟦️.ts` | `c5527275f5a40a5238d78e956a97df2329e1cf3b8acb152206a19f81a49f321b` |
| `📚️library/🏗️build/✋️holds/📤️publication/🧬️schema/🔣️.json` | `90a44535858d0297028875d264be1904a96e0436cab199e8ca9cb6a22722b9b1` |
| `📚️library/🏗️build/✋️holds/📤️publication/🧪️vectors.json` | `9b1a598b30c02c2850e1e6067c213d216ef49cd0534749e11b68435f23377d02` |
| `📚️library/🏗️build/✋️holds/📤️publication/🐍️.py` | `220d69d6c1067b7a0538e5c8c478430276fbde27e2db6d70803e3a7a153bdfc2` |
| `📚️library/🏗️build/✋️holds/📤️publication/🧪️tests/🟦️.ts` | `8a12b2612aaa70d9f01cd7b16471db9c2842c90c825ad23b2f49949205a8dcb0` |

## Stage B: `promote-hold-stage` (source only)

- `promoteNativeV1`, `publishNativeV1`, `publishBootstrapV1` and the `promote` verb ask both holds themselves (`nativeApprovalRefusalV1`). So does the dwell promotion (`promoteVerifiedNativeV1`). Adoption still asks `native` only, as before.
- Rust: `publish`, `publish_bootstrap`, `promote` and `promote_running` take the checkout and ask (`approval_refusal`). The supervisor passes its worktree.
- Held: missing or broken file, missing entry, missing machine record, no named checkout. The verdicts are the shared publication vectors.
- A direct `promote` reads the checkout from `--worktree`, else from the installed entry. `--store` alone with neither is now refused.
- Limit: `--worktree` chooses whose hold file is read. The rule stops accidents, not someone who points it at another checkout.

| File (below `M`) | sha256 |
|---|---|
| `🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs` | `0430955488ac3c2bd33801cddd106f2a0b8c00a7b3f682d0cd1232e60d7708ac` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.d.mts` | `b2f7732302108b51f92ac7a1cf796e1d6c1c5ca734ab281150c67c72a1fd51ee` |
| `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🦀️.rs` | `ead47e14b91d659cfe33bca1164911cf09ccf220e80c79e6e9b587acd60e1ddf` |
| `🤝️shared-worktree/🔁️replica/🔄️native/🦀️.rs` | `234ab719a3cf5d9d1dd357f4e4c444dd96ddb55237f69216b8f374702ce5bbae` |
| `🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🦀️.rs` | `963d38dec6613fef7096c9bd9d485dad39210d41d35c5760841411628c6ac548` |
| `💻️client/🔌️mcp/📥️installation/🟦️.ts` | `cc4f899ab7df1dbc329a31b75cfed602586cb2b8d40de3b7e801151073bf59cd` |
| `🤝️shared-worktree/🔁️replica/🔄️native/README.md` | `d3305f7edf9e0816e50f22f3e68d023f838cadb7d22d9f191dc02e86ea04638f` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🧰️support.ts` | `932934367f0104680a17b4f1bb08bb8f380b3cdb992d2544e11314e4ff934326` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🧬️native.ts` | `dad90d74d9f161f33080dc837c6af0b030305b8689b41acec1872655a006ba53` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🟦️.ts` | `43f1d4f3928d1613a44931e3aa95bc7287f31eda7314c497e0b3305acd8cc2e2` |
| `🤝️shared-worktree/🔁️replica/🥾️entry/🧪️tests/🚮️withdrawal.ts` | `7dac8a484a40c5b7b62ad2d6d41e0b5074f8bb353b41d3d1a2b719c3f447a2f4` |
| `💻️client/🔌️mcp/📥️installation/🛬️adoption/🧪️tests/🟦️.ts` | `d4159e72ca8c6bf9e8e6392d63c313d8719abddec4f8cb759578e8ba988002c9` |
| `🤝️shared-worktree/🔁️replica/🔄️native/📤️publication/🧪️tests/🦀️.rs` | `d5b3db1c1413311e3117ab25ce61896175641066d7f18749eea54016696569d2` |
| `🤝️shared-worktree/🔁️replica/🏃️daemon/🛟️supervise/🧪️tests/🦀️.rs` | `97d65b4b604743d5a7377a11c4767a0fc8d1cf49463872d0865214a575f9ce03` |

## Tests run

Bun 1.3.14 on small scratch copies, stand-in stores, temporary HOME, niced, `SEMIO_REPO_SELF_REINSTALL=off`, load about 50. "Live" is the live code with the staged tests.

| Test | Result | Exit |
|---|---|---|
| A publication tests, live | 34 pass, 1 fail (unnamed checkout: `unfleeted`) | 1 |
| A publication tests, stage | 35 pass | 0 |
| A green-heal tests, live | 22 pass, 4 fail (held server got `staggering`) | 1 |
| A green-heal tests, stage | 26 pass | 0 |
| A `🟢️green` tests, live and stage | 40 pass, 2 fail on both | 1 |
| A publication oracle (Python) | 12 verdicts hold | 0 |
| A heal oracle `holds` rows | `[F,T,F,F,F]`, equal to the vectors | 0 |
| B behavior probe, live | publish and promote **succeed** under held holds | 1 |
| B behavior probe, stage | both refused | 0 |
| B `🧬️native.ts`, 12 selected, stage | 12 pass, 10 filtered out | 0 |
| B `🚮️withdrawal.ts` | 5 pass | 0 |
| B adoption tests | 7 pass | 0 |
| B `🥾️entry/🧪️tests/🟦️.ts`, 1 selected | 1 pass, 34 filtered out | 0 |
| live publication tests with B's files | 33 pass | 0 |
| B boot program `self-test` | `boot-self-test-ok 58` | 0 |

The 2 green failures ("adopt" fallback, "1 contract file(s) differ") are the ones the first report names. With the default 5 s limit a third case timed out under load, so the green runs used `--timeout 60000`. The probe was a throwaway file, not part of the stage. The entry test harness ends its own sandbox processes with SIGKILL.

## Not run

- No typecheck, no `repo stage test`, no Cargo. **Rust is not compiled**; `rustfmt` only parsed the staged files.
- The other boot tests that start processes (the rest of `🧬️native.ts` and `🟦️.ts`, boot channel, gate, liveness). B changes their sandbox hold file to release `w1`.
- No end-to-end install, heal or boot refresh.

## Commands

Set once, from the repository root:

```sh
cd /Users/ueli/Documents/semio
export SEMIO_REPO_SELF_REINSTALL=off M="🧰️framework/🛍️products/🦑️repo/🔨️modules"
Q=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/hub-slot.py"
A=~/.local/share/semio/publish-gate-2-stage B=~/.local/share/semio/promote-hold-stage
L="$M/📚️library/🏗️build" C="$M/💻️client/🔌️mcp" R="$M/🤝️shared-worktree/🔁️replica"
P="$L/✋️holds/📤️publication" H="$L/🌐️remote-execution/🛰️sidecar/🚦️ready/🩹️green-heal" G="$C/🔨️build/🟢️green"
```

Typecheck of the live gate and stage A (the gate's 14 paths minus its schema, vectors and Python file, plus stage A's heal files):

```sh
python3 -I "$Q" worker-readiness repo stage typecheck $A -- "$P/🟦️.ts" "$P/🧪️tests/🟦️.ts" "$P/🧪️tests/🧫️released.ts" "$C/📥️installation/🟦️.ts" "$C/🟦️.ts" "$G/🟦️.ts" "$C/📥️installation/🧪️tests/🏛️release-origin.test.ts" "$C/📥️installation/🧪️tests/🚚️local-stage.test.ts" "$G/🧪️tests/🟦️.ts" "$G/🧪️tests/🩹️recovery-wiring.test.ts" "$G/🧪️tests/🛂️trust.test.ts" "$H/🔌️real/🟦️.ts" "$H/🧪️tests/🟦️.ts"
```

Tests of A (expect the 2 known green failures):

```sh
python3 -I "$Q" worker-readiness repo stage test $A -- "$P/🧪️tests/🟦️.ts" "$H/🧪️tests/🟦️.ts" "$G/🧪️tests/🟦️.ts"
```

Tests of B:

```sh
python3 -I "$Q" worker-readiness repo stage test $B -- "$R/🥾️entry/🧪️tests/🧬️native.ts" "$R/🥾️entry/🧪️tests/🟦️.ts" "$R/🥾️entry/🧪️tests/🚮️withdrawal.ts" "$C/📥️installation/🛬️adoption/🧪️tests/🟦️.ts" "$P/🧪️tests/🟦️.ts"
```

B also needs, before landing:

```sh
python3 -I "$Q" worker-readiness repo stage typecheck $B
python3 -I "$Q" worker-readiness repo stage cargo $B -- test -p semio-framework-replica-native -p semio-framework-replica-daemon
```

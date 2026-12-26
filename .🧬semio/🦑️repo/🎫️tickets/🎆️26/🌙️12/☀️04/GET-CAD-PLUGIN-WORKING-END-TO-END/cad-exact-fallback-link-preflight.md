# Exact CAD fallback link preflight

The managed release stopped before its build graph because it needed 6,947 MiB against a 6,144 MiB quota. The owner collector reported zero files removed. The existing named release linker has an explicit source opt-in for `/Users/ueli/.l/3f08/s/repo-3` at `sha256:57a0119eb43b5760e77bff0c45f79839728dcd4767e746b034c12fe898c25a63`. This preflight ran no compiler.

Run `production/link-large-edit-guest.sh` through the registered host-capacity route with `CAD_LINK_SOURCE_ROOT` and `CAD_LINK_SOURCE_DIGEST`. Set `CAD_LINK_PREFLIGHT=1` for the lightweight input check. The fallback keeps the warm Cargo home, target, and build directories under `~/.sbc/{cargo,t,b}`. At preflight those directories and the pinned nightly binaries existed, with 24.41 GiB free on the cache volume. Compiler runs receive new log paths and preserve the original `link-cad.log`.

The managed consistency receipt and full execution manifest report the requested root and digest. The preflight verified ten exact files against the execution manifest, including both repaired Rust modules, the regression source and JSON fixture, and Cargo inputs. The store patch is `d18f61db834dea681774b05edf45274ef16b91601f15d20480f20a2a69f0cd33`, the child-group publication patch is `d4e033231fab6fa15342dfcf5766d311d80fe0626ffeac10ee1993676653d185`, and the language-neutral test fixture is `229d205fd822b7710c1e1a4c7367c8c138f77654bbda3524e7086f88bb191a5a`. The good digest passed in `20261226T171658740Z-7050-fhsu0n` and the mismatched digest was refused before compiler setup in `20261226T171725351Z-8270-wr7jk9`.

The ticket helper itself comes from the live ticket because `repo-3/.🧬semio` points there. Its `cargo-arguments` command now loads the profile producer from the managed lane when the override is set. The command emitted the exact managed CAD manifest for `wasm32-wasip2`, the named release profile, and `lto="off"`. Cargo runs in the managed root and uses one job and one linker thread.

Run `20261226T172010781Z-22995-ht08hd` independently compared current workspace files, managed source bytes, and the admitted execution manifest. All eight matched. This covers the typed-submit action mapper, command handler, integration test, dispatch fixtures, and typed-values JSON, plus the two pane-roster Rust files and pane-roster fixture. The typed-value and pane-roster fixtures have SHA-256 `4420db3af97c2dc9ee049e3f385f2aeb7b74f987cd5a8916d68ecc228b1a432e` and `be5afb3111c2f2a96140882280645ccd865657b8724ed4eca700700ec253134e` respectively.

## Custody and comparison

The repository lane-reader registration protects the snapshot against retirement. The exact-lane lease protects it against refresh by a competing managed owner. The normal root snapshot route takes that lease and opens a pinned capture-manifest file. [Lane lease](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🔒️lease/🟦️.ts:104) · [Reader registration](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/👁️lane-readers/🟦️.ts:19) · [Managed root execution](/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🟦️.ts:781)

The fallback entered the 4,100 MB capacity queue as run `20261226T171743172Z-9013-ev5xyw`. Its separate custody witness `20261226T171909206Z-17089-afiql2` acquired the repository's exclusive lane guard and waits for terminal status before rechecking the lane, receipt, and execution manifest. That witness starts after the fallback was submitted. The file identities below support a separate comparison against the capture manifest, which the witness does not hash.

The metadata observed at 17:18:36 UTC in run `20261226T171836571Z-13998-hp4k72` had directory device/inode `16777229:430467816` and capture generation 907. The capture and execution manifests each name 207,955 entries. A post-run check can compare the identities and digests below, then recheck the selected file bytes against the recorded execution manifest. Those comparisons show whether the managed capture changed and whether checked files still match. Continuous custody of the lane comes from the lease. A complete byte recheck of all execution-manifest entries is a separate filesystem scan.

| File | Inode | Modified time, nanoseconds | SHA-256 |
|---|---:|---:|---|
| `repo-3.receipt.json` | 430873630 | 1798305086689206849 | `3fd1e43a9c4956b4eb5ad0777882f14f6b18924d434b0a87edd94d240ad60d6c` |
| `repo-3.lane.json` | 430873587 | 1798305085244588570 | `f45b85ed1bd899a627ffdad88eb7b60b3f65eecf3bad366f9a1d37866261aca0` |
| `repo-3.manifest.json` | 430849386 | 1798305063020431545 | `6d155f5b995f06ae709a900a568c47f62c7805b7d0689f6eeffdb475230fadfe` |
| `repo-3.execution.json` | 430873631 | 1798305086824839889 | `3b9569ae8b5175ef89890052ae68671dbe9933826e766aa53798d205925277ba` |

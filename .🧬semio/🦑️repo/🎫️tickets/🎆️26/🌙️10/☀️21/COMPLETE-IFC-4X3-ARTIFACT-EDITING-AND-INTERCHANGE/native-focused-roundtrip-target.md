# Focused retained IFC round-trip target

The active editor-behavior integration binary includes tests.rs (76,290 bytes, 38 test declarations) and tree-probe-tests.rs. The exact blank-to-wall case uses the private retained_edit_control_case helper, which in turn uses loaned, reference_operation_wire and retained_contiguous_owner_loan from that same test module, the original owner fixture policy, command work and funded closure. A codec-only target constructed from a manually authored snapshot would not prove the retained insertion chain.

After the active owner receipt settles, a legitimate refactor could move the retained test helper and its required private support into one shared source-owned test-support module, move the single blank Details insertion/retype/export/reopen case into a focused module, and register an additional editor-created-roundtrip integration target in the same IFC4x3 Cargo manifest. The existing editor-behavior suite should import the same shared helper rather than duplicate it. The focused target must retain the same fixture JSON, original caller, paid command and close path, inverse verification, STEP encode/reopen and stable ID/type/GlobalId checks. Run the existing suite and focused target through repo test-rust; record actual compiler peak before asserting the split saves memory. A separate independent IFC parser still needs actual exported bytes under owned custody.

No ordinary source was refactored while run 20261229T235148361Z-51331-fm5t5v is waiting. The target is a design, not an implemented or type-checked target: a genuine Rust type-check needs the same declared dependency graph and admitted Cargo owner; no lighter type-check route or measured peak has been established. No source was copied to the ticket and no duplicate compiler was started.


## Guarded split preimage

The exact four helper bodies (`loaned`, `reference_operation_wire`, `retained_contiguous_owner_loan`, `retained_edit_control_case`) and the existing blank-to-wall test each occur once. `native-roundtrip-split-preimage.ts` reads them only in memory and records source and function hashes; final run `20261230T071331175Z-44422-o7l0sz` passed. Its initial locator missed generic `loaned<T>` (`20261230T071319524Z-44050-iz6ub7`) and was corrected. Both peer agents reported no overlapping edits, and the scoped paths were claimed. No source was copied into the ticket or changed.

The existing behavior root includes `🧪️support.rs`, which itself declares `tree-probe-tests.rs`; including it in the new target would retain that large module. The focused root needs equivalent minimal imports and the same shared extracted paid-command helpers, while the original behavior suite must reference those same helpers and the same moved test module. The stage path beneath the ticket is near the 256-character ceiling even before owner metadata: the proposed helper and test paths were 251–252 UTF-16 units, so a safe atomic `repo land` stage layout has not yet been established. No non-atomic ordinary write, Cargo run or memory claim has been made.


## Object-staged focused target

The land owner's flat `objects` representation avoids the deeply nested stage paths. Guarded stage generation `20261230T071531704Z-49002-kbate1` prepared six postimages under the ticket's generated stage; it rechecked the four exact source hashes and required the three new target files to be absent. The candidate extracts the four original paid-command helpers into shared support, moves the unchanged blank-to-wall STEP roundtrip into a shared test module, registers that module in both existing and new integration roots, and gives the focused root minimal imports without tree-probe. No ordinary source was changed.

Independent ticket test `20261230T071804371Z-60558-ymfn8l` passed one test / 21 assertions: hashes of all four original helper bodies and the exact original wall test match, both roots select the same test module, focused root omits full behavior support and the staged Cargo manifest names the new target. This verifies byte preservation and wiring, not Rust type correctness or a runtime result.

The single managed `repo stage cargo` check of `editor-roundtrip` is run `20261230T071546185Z-49866-5640z1`, terminal session 2789. The owner built a managed overlay and a new lane, fetched 63 missing registry crates, and awaits its normal 1664 MB Cargo grant; no check verdict or measured target peak yet. It has not modified live sources. Atomic `repo land` gates and actual focused and existing suite execution remain outstanding; do not claim a memory reduction from target selection alone.


### Staged focused target, 07:22 UTC

The owner stage uses hashed objects and guarded bases for six paths; ordinary Rust files remain unchanged. The content-preservation test passed 21 assertions (run `20261230T071804371Z-60558-ymfn8l`). The normal staged Cargo check `20261230T071546185Z-49866-5640z1` is still waiting for its 1,664 MB admission; it has no Rust verdict. The prior 43-test-unit run was abandoned without a result. The atomic `repo land` gate will check live bases and the complete overlay before applying anything. No resource-shape improvement is claimed until the focused compiler actually runs.


### Staged Cargo result, 08:06 UTC

The managed shared-store prototype check of `editor-roundtrip` passed (outer run `20261230T071546185Z-49866-5640z1`, inner Cargo `20261230T071721972Z-52463-o56nxn`). This checks Rust compilation, not execution of the STEP round-trip. All six live bases matched again in run `20261230T080633350Z-19512-mkcd2i`. Atomic landing was submitted as `20261230T080638951Z-20342-237hki`; its outcome was pending at this observation.


### Post-landing runtime command

Once the owner landing succeeds and current target ownership is verified, use the normal exact integration selector:

```text
repo test-rust semio_s_artifact_stdio_ifc_4x3::editor_roundtrip::blank_wall_roundtrip::blank_details_retained_edits_preserve_wall_identity
```

Inspect the reported selected target and require one executed passing test; compilation, an empty filter, or an infrastructure refusal are not acceptance. Do not start it alongside another heavy lane.


### Landing refusal and staged runtime test

Official landing `20261230T080638951Z-20342-237hki` exited 1, applied nothing: seven lockfile graph mismatches failed limits, and tool-check was unverified because its captured implementation refused a TypeScript require. Rust was skipped. The exact focused test has been submitted separately through the normal staged Cargo owner as `20261230T084330562Z-83275-zr7774`; its verdict is pending. The prior successful staged Cargo check is compilation evidence only.


### Independent lock audit

Read-only live TOML comparison `20261230T092457744Z-81570-rqbmxs` independently confirms the seven recorded IFC lock graph failures: the derived-replay dependency is absent; the media-ingress package and media dependency are absent; three old media dependencies remain; and the view transient dependency is absent. The raw comparison also reports a UI-contract spelling difference caused by a dependency alias and does not establish an eighth failure. It read only live manifests and lockfile, not the retained test overlay.

`repo stage lock` is the documented owner to regenerate and stage locks for changed manifests inside an overlay. A no-op manifest change in a separate guarded stage can be investigated after the runtime owner settles, with source/base verification and the owner gate; it must not write or refresh the running test stage. The advertised global `--dry-run` is rejected by this subcommand (receipt `20261230T092438269Z-80772-5y88zy`, exit 2), so no lock normalization was performed. The failed tool capture remains a separate landing gate.

The current stage-lock implementation calls stageCargoIngressV1 for each regenerated workspace and waits for normal capacity; it therefore cannot run as a separate no-Cargo preparation while the runtime owner is queued. A newer batch implementation emits a distinct receipted lock stage with closure/input pins, but its prerequisites and availability in the active captured CLI have not been established. No second lane was started.

## Exact staged runtime verdict

The managed native test passed one selected case, `blank_wall_roundtrip::blank_details_retained_edits_preserve_wall_identity`, in outer receipt `20261230T084330562Z-83275-zr7774` and inner receipt `20261230T084512283Z-90767-1ds804`. Both current structured records ended with exit 0. Stage lock preparation started under `20261230T161130958Z-42532-l2hh2n`. The ordinary native landing remains pending.

The official lock stage ended with exit 1. Its dependency closure selects 254 of 306 workspaces and the first workspace, `✏️s`, refused an offline missing pinned `parry3d` entry. Inner receipt `20261230T161449198Z-49023-hcr7cf`. The stage applies no ordinary changes at this point. Targeted registry query for the existing locked version `0.17.6` is queued in `20261230T161529504Z-50333-exxln3`.

The registered generic query downloaded `parry3d 0.17.6` but the stage still could not resolve it offline. The same managed overlay resolved the complete `✏️s` workspace online with exit 0 in `20261230T163038985Z-82563-cwn9h0` (inner `20261230T163154490Z-85221-9fjbxw`). No ordinary files were written. The official offline lock retry runs in `20261230T163234311Z-86473-c94014`.

# Nail-Enabled Wood Descriptor and Explorer Audit

The live Wood descriptor and immutable fresh checkout `911fadd0ddde` contain the same 126,820-byte machine catalogue. Descriptor role is `extension`, execution is declarative, and the mirrored manifest/contribution payloads are byte-equivalent. Both advertise `process.machines` for `process3d-play`, module `wood`, with English and German labels. The packed descriptor contains exactly one length-prefixed copy of the exact catalogue payload. The current catalogue has 20 machines and 28 capability rows; `nailGun.nail` uses `nailGunContact` and all 30 flattened recipe parameter references resolve to the 30 unique Nail parameters. Its recipe shape matches the current Process3D JSON schema branch by discriminator, required fields and vector lengths; this read-only check is not a native decode or full schema-validator run.

The current editor accepts scoped `process.machines` contributions for the app, decodes all machines under the rejecting JSON policy, and groups their capabilities into catalogue sections, so one unrecognized recipe could suppress an entire module. All 28 Wood recipe discriminators have branches in the live schema. Four apparent unbound `timber` values from a naive reference scan are typed material literals, not parameter references. The Wood machine JSON is 126,820 bytes (145,852 when escaped) under the 256 KiB per-string limit; a sampled four-extension scoped envelope is 587,086 bytes under the 1 MiB contribution limit. This static inspection does not prove that the component activation receipt and editor snapshot are mutually compatible or that an explorer section actually renders; the fresh browser run must establish that.

Fresh build log `🗑️generated/process3d-fresh-bounded-placement-and-nail.log` records immutable checkout `911fadd0ddde`. While compiling, port 6024 refused connections, and no browser acceptance has been claimed. The retained port 6022 was not touched.


## Fresh acceptance outcome

`process3d-new-machines-browser.mjs` now includes the actual Nail Gun / Drive Nail packed labels and checks the source-backed active-tool guidance to confirm backing, fixtures and trigger, then cancels without committing. The case was not run: fresh checkout `911fadd0ddde` failed its component build with E0284 at `🪚️cut-shapes/🦀️.rs:107`, where `local_datum` uses `std::array::from_fn` without a fixed array length. Cargo exited 101 and the process component was not linked; port 6024 remained unavailable. The exact build log is `🗑️generated/process3d-fresh-bounded-placement-and-nail.log`.


## Nail placement exhaustiveness fix

Fresh snapshot `8864ab03eed7` exposed two E0004 omissions in the editor placement source: `valid_tool_dimensions` and generic `ghost_json` lacked `NailGunContact`. The live fix adds calibrated finite/positive Nail and tool checks, makes the generic ghost return none so the existing dedicated fixture-bound ghost remains authoritative, includes Nail in the typed pre-position arming path and refuses Nail from generic `resolve_placement`. The retained pointer handler already calls `nail_fixture_for` and the dedicated Nail command. A new local unit law derives valid and invalid dimensions from the shared neutral fixture; pinned rustfmt syntax passes through `repo`, but the unit law has not been compiled or run.


## Clipboard match and custody

Fresh `d9674aad0eed` found one E0004 in `pose_of_mut`: the no-pose `NailGunContact` case was missing. The live match now includes it and generic paste rejects Nail steps because backing identity and fixture evidence must be reauthored for the selected members. Pinned repo rustfmt completed successfully. The corrected fresh session is recorded in `🗑️generated/process3d-fresh-nail-clipboard-custody.log`; browser verification remains pending until port 6024 is ready.


Fresh snapshot `1fec9501f81c` includes the Nail clipboard fix, but its component build was refused before compilation: 6,141 MiB required including reserve versus 5,794 MiB available on the home Rust compiler mount, a 347 MiB shortfall. No units or components were staged and port 6024 remained unavailable; the browser suite was not run. No cleanup or restart was performed by the browser watcher.

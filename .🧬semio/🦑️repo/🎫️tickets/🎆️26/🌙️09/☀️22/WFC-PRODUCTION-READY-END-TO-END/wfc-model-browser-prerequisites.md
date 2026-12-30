# WFC model and browser prerequisites

`components describe` accepts either `--all` or multiple explicit component IDs. It builds the selected pass plan through the same owner preparation, source and stage authority; separate selections are supported, but their success is not an all-components completion receipt. Coverage across every deployed owner and the independent global descriptor/channel checks remain necessary. For example, after the Forms workspace planning defect is corrected, a supported selected invocation is `SEMIO_BUILD_MODE=release repo components describe wfc --profile release --facet model --snapshot-sources` (the established script ingress may equivalently use `repo tools exec --light bun -- 📜️script.ts components describe ...`; caller build mode must match profile). A grouped selection adds IDs before the flags; do not combine IDs with `--all`. This is a command shape, not evidence that the full global gate has passed.

The browser stage plan includes describe and model, then transpile, optimize, browser and completion with actual component provenance. A previous model publication does not authorize skipping this browser pass’s linked-byte describe or model evidence. In `write` mode, `settleComponentDescriptorV1` only publishes the JSON/pack pair when byte-different; an equal pair is left in place. Source-cut authority still governs which target is read and written, so no manual pair substitution is justified.

Forms component manifest `🌎️hub/🧩️compositions/📋️forms/🧩️component/📦️packages/🦀️rust/Cargo.toml` names `workspace = ../../..`, resolving to `🌎️hub/🧩️compositions/📋️forms/Cargo.toml`, which lists that component; `🌎️hub/Cargo.toml` explicitly excludes the Forms subtree. The observed preparation error that looks for `semio-hub-forms-component` under 🌎️hub is a workspace-plan mismatch; runtime owns its correction. MCP `repo://build-surface` was independently reachable and read successfully during this check. No compiler was started.

# Renderer owner recovery

The World3d caller changed during the first peer survey, so no files were written then. A fresh survey found g1-m02 and g1-m17 exactly matching current caller SHA-256 `c9a6a856a1014f921262f33af034a4d83e7910246530365d5476c7c09bb2a972` and both target hashes. The following authored leaves were restored:

- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🎞️rig/📍️rest-pose/🟦️.ts`: `074bfd11cb75938e1fc7da42342e423f69de8c1f42bdb34ad2f0da8038673f78`.
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🖼️picture/🟦️.tsx`: `643a96798eb3814b6fe4d1623309235c7392721e08c5a36b310de8dc2cf0fdba`.

`🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚪️program-retirement/🧹️unload/🟦️.tsx` now imports the already authored `useHeldUpdateV1` from its existing DocumentLibrary shell owner, as in g1-m11’s prior caller; no duplicate hook was introduced. Picture rendering suite passes five tests (`20261227T055727129Z-13557-pg3gur`) and the rest-pose locale/no-rig samples pass (`20261227T055856474Z-19666-he3yx7`). The full React distribution linkage is checked by the release coordinator.

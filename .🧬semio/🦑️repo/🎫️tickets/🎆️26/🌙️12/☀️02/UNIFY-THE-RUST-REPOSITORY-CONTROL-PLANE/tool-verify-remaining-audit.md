# Remaining Tool Verification

`repo-cli/🏃️script-runtime/🦀️.rs` calls `🧰️tools/✅️verify/🦀️.rs` before Bun lookup. `tool-setup/📋️report/🦀️.rs` `VersionProbe::select` accepts only an exact authored catalogue row and supported probe/locator shape; a mixed selection falls back if any row cannot be selected.

## Node

Node is already native in current source: `Placement::Node` selects the authored bootstrap-node and PATH locators, the pinned bootstrap asset version, and `node --version` pattern. The shared native verifier owns setup lookup, physical tool admission, cancellation, child execution and bilingual report. Qualification requires a matching current binary and a differential for managed install and PATH/missing/version mismatch across platforms; do not implement a duplicate owner.

## Tectonic

The authored row is a hook rather than version mode, so current native selector falls back to Bun. The hook under `print/.../🔧️toolchain/🟦️.ts` enters print operation and storage scopes, acquires artifact scratch and prepared retained Tectonic material, runs its executable `--version`, requires exact `Tectonic <distribution version>`, and rechecks material custody. Replacing it with a bare version probe would weaken semantics. The native print execution plan already has Tectonic provider/version checks, but that is not proof it implements the same artifact material and recheck lifecycle. A native migration must own those storage and custody contracts and bounded/cancellable phases before claiming parity.

## Chromium

The authored row pins the revision in installed playwright-core browsers.json and runs a hook. The retained hook resolves the sibling package and executes Playwright registry logic: for every policy-declared executable, resolve its platform-specific executable path, require execute access, and run `_validateHostRequirements`. Successful location reports the chromium revision directory. A native directory-presence check would be insufficient; migration requires an authored cross-platform equivalent of both executable resolution and host requirements or a maintained owned interface to Playwright, plus controlled missing executable, bad host requirements, version/revision and path-override fixtures. This is wider than Node.

## Fleet Retry

Fresh signed preflight returned no eligible worker, so the bounded retry made no public request. Receipt: `🗑️generated/routes/named-profile-legacy-telemetry-retry-placement.json`.

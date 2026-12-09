# Cargo profile argument bounds exceeded

## Trigger

`@semio-tech/semio-tech-play:build:prototype` (native driver, `--configuration=prototype`). The failing call is `appendCargoProfileConfigurationArgumentsV1` reached through `cargoProfileInvocationArgumentsV1` from the Cargo configuration ingress (`captureCargoProfilePolicySourcesV1` path) for a prototype build of a `runtime` workspace owner (the plugin and extension Cargo workspaces refreshed just before the failure).

## Which bound

`Arguments.maxItems` (512) in `mode/cargo/schema` was applied twice: to the declared arguments (correct) and to the final invocation `declared + 2 * selectors` (wrong). Nothing else came close: selector bytes are about 60 per selector (limit 4096 each) and the serialized size is far below 1 MiB.

## Why

The profile policy emits one `profile.prototype.package."<name>".opt-level=N` selector per authored package row. Prototype WASM and browser roles use the union of the native and wasm authored rows. Measured from `constraints/json`:

| group | native | wasm | union | prototype wasm selectors |
| --- | --- | --- | --- | --- |
| repository | 51 | 176 | 213 | 227 |
| framework | 48 | 175 | 209 | 223 |
| runtime | 79 | 162 | 227 | 241 |

Each selector becomes two arguments (`--config`, value). 241 selectors give 482 arguments, and the declared Cargo arguments (`build`, `--manifest-path`, `--profile`, `--locked`, `--target`, `-p ...`, `--`, program arguments) push the total over 512. The selectors themselves are legitimate and not duplicated (`uniqueItems` holds); the profile policy already caps them at `maximumSelectors` 256, which alone allows 512 `--config` arguments. The old invocation bound of 512 therefore contradicted the policy's own maximum.

## Fix (principled derivation, no compaction)

`mode/cargo/schema/json`:
- `Protocol` now declares `maximumDeclaredArguments` 512, `maximumSelectors` 256 and `maximumInvocationArguments` 1024.
- New `Invocation` definition (`maxItems` 1024) for the final argument list. `Arguments` (512) stays the bound for declared arguments only. 1024 = 512 + 2 * 256.

`mode/cargo/ts`:
- Every bound is checked separately before the generic schema validation and throws a message naming the bound and the observed size, English then German, for example `Cargo profile declared arguments 513 exceed the bound 512. / Cargo-Profil-deklarierte Argumente 513 überschreiten die Grenze 512.` (declared arguments, selectors, invocation arguments, bytes per argument, serialized bytes).
- Shape violations keep the existing `Exact finite Cargo profile selector DATA required` refusal.

Emitting one inline table per package was rejected: the selector list is the canonical, digest-bound and TOML-verified representation (`verifyCargoProfileConfigurationV1`, profile digest, the profile tests), and the derived bound removes the contradiction without changing that representation.

## Tests

`mode/cargo/tests/ts` (new):
- the invocation bound equals `declared + 2 * selectors` and matches the profile policy's `maximumSelectors` and `maximumSelectorBytes`, plus the schema `maxItems` values;
- maximal declared arguments with maximal selectors are admitted and validated by Ajv (independent library) against `Invocation`;
- a 241-selector prototype WASM invocation, which failed before, is admitted and keeps the `--` delimiter tail;
- each exceeded bound names itself and its observed size in English and German;
- malformed, foreign-mode, duplicate and NUL selectors stay refused.

Results:
- `repo test-file` on `mode/cargo/tests/ts`: 5 pass, 0 fail (first run failed on the per-argument byte case because the generic schema refusal came first; the byte bound is now checked before schema validation).
- `repo test-file` on `profile/tests/ts` (existing consumer of the append function) passed afterwards: 22 pass, 0 fail. `repo typecheck` stalled on another machine's broken edit and was not rerun.
- No full play build was run. The 241-selector case above reproduces the failing shape (482 config arguments plus declared arguments) without Cargo.

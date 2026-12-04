# 🔎️ Provider Designation Under a Command Snapshot

## Root cause (verified by reading the code)

`issueRepositoryScriptProvidersV1` wrote `SEMIO_SCRIPT_PROVIDERS` with absolute module paths derived from its own `import.meta.url` (the live checkout of the issuing parent). `loadScriptProviderV1` imported those paths verbatim. A script child running from the command snapshot (`~/.l/3f08/s/repo`) therefore loaded the provider (and its whole process/invocation graph) from the live tree, a second copy whose invocation-birth WeakMap did not know the child's invocation: `birthOf` threw "Live Original process issuance required". Every port and any mixed-root module identity was affected.

## Design: the mismatch is unrepresentable

The wire carries only slash-separated paths relative to the implementation root; the loader resolves them against the root it runs from.

- `SCRIPT_PROVIDER_ROOT_V1` (framework `🔌️providers/🟦️.ts`): the root holding the loader itself (four directories above it). Domain-neutral, no marker files needed, so it also works in hermetic checkouts.
- `writeScriptProviderMapV1(providers, root = SCRIPT_PROVIDER_ROOT_V1)` relativizes absolute paths and refuses any path outside the root.
- `readScriptProviderMapV1`: the schema now rejects absolute, drive-letter, backslash and `..` paths; no legacy absolute support.
- `loadScriptProviderV1` / `loadScriptProviderSyncV1` take an optional `root` (tests), resolve against it, and refuse a resolved path outside it with an en/de message ("lies outside the implementation root" / "liegt ausserhalb der Implementierungswurzel"). The module cache is keyed by the resolved path.
- Repo issuer is unchanged in logic: it passes the absolute paths of its checkout, which are relativized on the wire.
- Hermetic entry (`🏗️build/🏃️execution/🔒️hermetic/🚪️entry`) merges the checkout-relative repository designation with the workspace-relative class replacements and writes it through `writeScriptProviderMapV1`; the child resolves all of it against the root it runs from (the hermetic workspace), which the Bazel hermetic-classes law confirmed (an earlier draft that resolved replacements against the entry's root failed there and was fixed).

## Similar designations

Searched `🧰️framework` for environment variables assigned from `import.meta.url`/`fileURLToPath`/`__dirname` and for `NODE_OPTIONS`/`BUN_OPTIONS` preloads: no other inherited module-path designation exists. `SEMIO_RUNTIME_NATIVE_PROVIDER` is an externally supplied native addon path (not derived from the issuer's module location) and is left alone. `SEMIO_FLEET_BOOT_ROOT` is a daemon boot override, not inherited module identity. The runtime-entry closure case is covered in `🔎️runtime-entry-snapshot-root.md`.

## Files

- `🧰️framework/🔨️modules/🏃️process/🔌️providers/🟦️.ts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts`, `🧪️tests/🧫️fixtures/🔣️.json` (roots A/B corpus, outside-root corpus, Ajv oracle for the schema)
- `🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔌️providers/🟦️.ts` (re-exports the root)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏃️process/🔌️providers/🟦️.ts` (docstrings), `🧪️tests/🟦️.ts` (wire is relative, no checkout location)
- `.../🏗️build/🏃️execution/🔒️hermetic/🚪️entry/🟦️.ts`
- `.../⚡️caching/📦️artifacts/📋️native-orchestration/🧪️tests/🗺️owner-test-manifests/🟦️.ts` (test provider now lives under the root's `🗑️generated`)

# React Serve Binding

Strict ownership is enabled only for the managed two-human React serve. It refuses an occupied port before spawning, generates a fresh challenge for the child, and requires the actual Vite listener to return its schema-valid variant, renderer, profile, and resolved `/_semio/hub` proxy target. A relay override, missing Hub proxy, different Hub or shell, wrong challenge, and child exit cannot produce readiness. The child alone is stopped. Other callers retain their established reuse behavior. The challenge fetch has a three-second bound and combines that timeout with cancellation; the boot loop and stop retain their existing bounds.

This binds the browser listener to the proxy configured after the Hub session; it does not establish source-cut provenance or prove application-level connectivity to the Hub. The active Hub and browser were not started or changed by this work.

The language-neutral fixture and schema were compared with Ajv. Lightweight Node checks passed for the schema, challenged HTTP response, incorrect nonce, relay override, occupied-port refusal without spawn or termination, and strict spawn/challenge/cleanup using an ephemeral listener. The repository remote-only test call did not return and was cancelled. No full test suite, typecheck, actual Vite serve, browser, or Hub integration run was performed under the active native-job constraint.

SHA-256 at completion (paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev`):

- `🔌️vite-plugins/🧾️serve-receipt/🔣️joined.json`: `fbba13480ca35c8a02bf01967079f8992fb1f766e1710b528ebcb652990bf825`
- `🔌️vite-plugins/🧾️serve-receipt/🧪️tests/🔣️joined.json`: `9e48fc3d386146d188d42097cd62af8cdf56d9d4de6416762add81417dc7f725`
- `🔌️vite-plugins/🧾️serve-receipt/🟦️.ts`: `c4ac0d9cc09c8efbad8d900579915922943d2d1c1ae3e99a9ad1238bca60e6df`
- `🔌️vite-plugins/🧾️serve-receipt/🧪️tests/🔬️joined.test.ts`: `8f4a2a8d1944fc8a81a9af7f913f6bd8bf6967a4bca29905d7170b823e2ff62f`
- `🚀️local-hub/🏃️execution/🟦️.ts`: `a1ae7585eb8af0e85a9dab4cb82ceba4e8a55edfe500f19dc8ca54836b90a64b`
- `🏗️builder/🌐️vite/🟦️.ts`: `cd48d44d1ecad85cd45226162517164581008789aa27aae064441717af84dc45`
- `🧪️tests/🧮️program-matrix/🟦️.ts`: `c354a469df3cd8b76378d983d76608e733899afc7ef639171dceedeff6ef7bce`
- `🧪️tests/👥️two-human/🟦️.ts`: `c593935d5e0264afdc8fdae13681ae61c62c58fe582399ed664171d8615b3bb7`


## Listener Proof Hardening

The child receives a fresh 128-bit secret through its environment; HTTP carries an independent fresh 128-bit challenge. The response includes a fixed 64-hex HMAC-SHA256 of the UTF-8 JSON array `[version, variant, renderer, profile, hubUrl, challenge]`. The verifier checks the closed schema and uses `timingSafeEqual`. It retains at most 4096 response bytes while streaming and cancels an oversized or failed response. The existing CAD receipt is unchanged. This protects against an unrelated protocol-aware HTTP listener that sees the public challenge; it does not protect against same-account access to the child environment or build state.

The fixture's known HMAC was independently generated with Python's `hmac` and `hashlib`. Lightweight Node checks passed using Ajv for the schema, the known proof, the genuine listener, wrong secret, a forged listener that reflects the public challenge, and an 8192-byte response. A live Vite server and actual managed `repo run` were not launched.

The build backend registry `🏗️build/🔌️backends/📋️registry/🔣️.json` declares Nx as default; `🧭️invocation/🟦️.ts` allows `SEMIO_BUILD_TOOL` to override it. The `repo` tool registry is inherit-mode; `startToolV1` calls `toolEnvironmentV1` on `options.env`, and the repository-wide deny list does not match the nonce variable. The Nx command adapter `⚡️caching/🚀️bootstrap/🔌️nx-plugin/📤️arguments/🟨️.mjs` spreads `process.env` into the delegated task environment; its on-disk command source contains the command and invocation digest, not that environment. The serve's `playPollingEnv` uses `devToolingEnv`, which spreads the inherited process environment. Vite's `projectViteCommandEnvironmentV1` and `viteCommandChildEnvironmentV1` remove specific names, not this variable, and the latter is passed to the actual Vite command. A lightweight check exercised the real repository tool filter and Vite projection and spawned a Node child that received a fixture value. This does not constitute a test of the complete managed Nx action shell.

For an explicit Bazel backend, `bazelActionEnvironmentV1` allows this `SEMIO_` name and `writeBazelRuntimeV1` serializes the action environment into its `runtime.json` with mode 0600; the executor reads it and passes the task environment to its command. That file is outside the action key but is not exclusively a process environment. The per-child key is therefore not safe against a same-account filesystem reader; no claim of that protection is made. The existing Vite runtime-channel mechanism begins inside the serve after the build action has already received its environment, so it does not by itself remove that earlier Bazel serialization.

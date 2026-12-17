# Canonical Joined Serve Hook

The existing Local Hub Vite plugin now owns joined receipt installation in its serve-only `configureServer` hook. When the per-child secret is present it reads the exact final Vite `define` values for variant and renderer, the final mode through `readBuildMode`, and the final Hub proxy through the existing receipt implementation. Missing or malformed values, a non-React renderer, unsupported mode, absent Hub proxy or relay override fail closed. Without the secret the ordinary Local Hub session behavior remains unchanged. The builder's joined-specific import and plugin insertion were removed; its CAD receipt remains intact. There is one registration owner and no fallback registration.

The shared-plugin and builder edits were prepared after reading both live files and written sequentially in one script invocation. They were not a filesystem-atomic transaction. This modifies the live tree only, not a cut already captured by a running process.

Lightweight Node checks passed for nine language-neutral final-config cases, genuine HMAC challenged listeners for prototype and release with non-default variant, wrong key, Ajv schema validation, and no-secret ordinary session registration. The focused test file contains the same cases. No actual Vite, Hub, browser, full test suite or typecheck was run during the active native build. No claim is made that an already-captured cut has this change; verify the exact cut before launching a new owner.

SHA-256 at inspection, paths relative to `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev`:

- `🏗️builder/🌐️vite/🟦️.ts`: `a307f40dad70865179bffa5243f49598acb79ce94146528e0a4d5da2ad3ea734`
- `🔌️vite-plugins/🟦️.ts`: `71a5af0a9f69d3c24408d00149b66b0bc263b729fc2ede4d86f750a7219d9d05`
- `🔌️vite-plugins/🧾️serve-receipt/🧪️tests/🔬️joined.test.ts`: `31566233f16e216c879d0112d6afff447e59cf4035de19db2ffd742ac2146a0c`
- `🔌️vite-plugins/🧾️serve-receipt/🧪️tests/🔣️joined.json`: `1a8fadf974bfb25c995261370833048ff2877a410a20fc1969b54be4129bbdfe`

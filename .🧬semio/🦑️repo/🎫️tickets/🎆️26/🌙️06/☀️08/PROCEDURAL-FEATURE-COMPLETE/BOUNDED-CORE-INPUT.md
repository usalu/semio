# Bounded compressed core input

The imported bounded-input module was absent when the regression was added. The initial core suite failed at module resolution. A source file appeared concurrently before implementation could be written; it was preserved without overwriting.

The added regression serializes the function with `toString()`, checks the 64 KiB chunk bound and downstream demand, cancellation and source-error propagation, and compares the complete compressed bytes and Node gunzip output with the original input. The existing suite also compiles the gzip delivery through both generated core loader routes.

Validation on 2026-12-26:

- `repo tools exec --light bun -- test ./🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🌐️browser-bundle/📦️distribution/🗜️cores/🧪️tests/🟦️.ts`: 3 passed, 0 failed.
- `repo tools exec --light bun -- -e 'await import("./🏢️semio-tech/🎡️play/🔨️modules/🌀️procedural-site/📜️script.ts"); console.log("site owner imports")'`: passed.

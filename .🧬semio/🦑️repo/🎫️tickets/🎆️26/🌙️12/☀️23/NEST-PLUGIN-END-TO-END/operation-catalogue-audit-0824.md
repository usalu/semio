# Operation catalogue audit 2026-12-28 08:24 UTC

The live authored `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/⚙️operations/🔣️catalog.json` and compact `🗜️runtime/🔣️.json` parse to different JSON values (Python independent comparison). SHA-256 authored: `338915a36c9d2f00a676dbf345bdb28cd5288a94c7b8f8c1a3578f8fc749c71d`; runtime: `9118d92d667131f06fee8cad64d72c5df346d9481355221139af75f4bed0520a`. Thus this mismatch is present locally as well as in the reported frozen remote cut.

The official `🗜️runtime/🟦️.ts` generator documents running `bun 🟦️.ts` in its directory; use the repo tool interface to invoke it. It writes JSON.stringify(JSON.parse(authored)) plus newline. Frozen MCP release preflight compares those exact bytes, so regeneration must precede capturing a fresh source cut. The adjacent runtime tests verify exact bytes and parsed equality. No regeneration or build was performed in this read-only audit.

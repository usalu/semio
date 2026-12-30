# Compiler wrapper mode handoff

The compiler store selected a sealed wrapper from the ambient process environment while exposing a separately admitted native environment to the build. When those disagreed, the selected local or fleet wrapper could receive the other mode's child environment. The wrapper launcher now accepts the explicit environment, and compiler storage passes the same native environment it publishes to the child. An absent remote-off switch still selects fleet; no identity or signing fallback was added.

The focused Bun test sealed actual wrappers for three language-neutral cases with opposing ambient and selected settings and verified the child chain; it passed one test with nine assertions. `cache-mode-oracle.mjs` independently validated the fixture with Ajv and checked the TypeScript syntax and environment handoff with the TypeScript parser; it passed. No compiler build was run.

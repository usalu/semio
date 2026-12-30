# Relative import preflight

Read-only lexical preflight of the repository build-graph owner, framework graph module, hub, and semio-tech Play production sources found one definite absent authored runtime input: `🌎️hub/🔐️auth/📤️credential-delivery/🟦️.ts:5` statically imports `./🔣️native-protected-bootstrap.json`, which is absent on disk and from `git ls-files` for that directory. The production module consumes its schema and policy in `deliverCredentialEnvelopeToChild`. Its test also imports absent `🔣️native-protected-bootstrap-test.json`. Check provenance and restore both from the authoritative current owner before any graph retry that traverses this module; do not invent schema content.

Other raw matches were example imports in documentation, a Bun virtual-module resolver string, and Vite asset imports with `?raw` suffixes; the lexical scan alone is not proof of their absence. This is not a full language resolver or a guarantee about other scopes.

Approved fleet mesh reads returned `missing` for both JSON paths on g1-m08 and g1-m07. Production Hub importers include `🎛️commands/🏗️build-and-dev/🟦️.ts:23` and `🚀️local-bootstrap/🧰️mcp-process-support/🟦️.ts:10`. No evidence in this scan proves either importer belongs to the selected Architect release dependency closure; classify as a definite Hub input defect, not a proven release blocker. No remote content was printed.

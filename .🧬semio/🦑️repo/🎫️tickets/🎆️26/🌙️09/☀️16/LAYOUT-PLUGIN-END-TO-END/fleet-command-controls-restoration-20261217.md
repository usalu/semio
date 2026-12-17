# Fleet command control restoration

The live command-selection module imported a missing fleet command control owner and its selection test imported that owner's missing neutral controls declaration. No copy of that owner was found in the retained cuts or 4,606 replica lost records checked. The existing actual `fleet run` parser consumes values for `--on`, `--platform`, `--capability`, `--headroom`, `--memory`, `--seconds` and `--language` before its literal `--` boundary.

Restored `🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/⌨️command/🚩️controls/{🔣️.json,🟦️.ts}`: the declarative controls and a named-worker classifier preserve last-option precedence and skip control values, stop at the literal boundary, and treat missing, empty, flag-shaped or `any` targets conservatively. This classifier only determines whether a sealed command must pin all nested kernels; it does not dispatch, authorize or validate fleet work. The existing fleet parser and resolver retain those responsibilities.

Direct pinned Bun import of actual command selection succeeded and classified a named worker true and automatic `any` false. The existing neutral routing fixture and independent SQLite control scan passed all 8 selection tests (317 assertions), including repeated targets, option values, malformed targets and literal boundaries. No build, worker launch or live service restart ran.

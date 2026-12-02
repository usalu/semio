### Cargo Artifact Completion

The Cargo child close handler referenced `diagnostics` outside its lexical scope. When Cargo exited, the handler threw `ReferenceError: diagnostics is not defined` before resolving `status`, leaving progress heartbeats and the diagnostics log open. The live driver log recorded this failure.

The diagnostics binding now encloses the close handler and is guarded when diagnostics setup fails. The existing language-neutral capture vectors cover successful and nonzero child completion; the nonzero case now requires the exit-status diagnostic. The native-artifacts test file routes to a 300-second suite, so it was not started alongside the acceptance build. A proposed lightweight evaluation of the actual handler could not run because the Node REPL forbids code generation from strings.

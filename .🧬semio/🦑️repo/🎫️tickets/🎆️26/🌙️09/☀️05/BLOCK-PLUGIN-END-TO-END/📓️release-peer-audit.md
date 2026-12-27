# Release peer and scoped build audit

Read-only `repo fleet status --section=hosts` reported m01, m03, m06, m08, m10 and m14 free in the host view, which is not an artifact freshness verdict. The worker view reported m03 and m08 still catching up, m10 withholding cargo/run capabilities, and m14 working with cargo/run withheld. `repo fleet why-not-ready` returned exit 2, fleet store unreadable. Thus a currently eligible peer for this exact task was not established.

The schema-owned shipped component output is `🌎️hub/🧩️compositions/🧱️block/🧩️component/📦️packages/🦀️rust/dist/components/release`, with component Wasm and `🧾️receipt.json`. The fleet mesh `listing` of that directory on m01, m08, m10 and m14 returned missing; m03 returned refused. Their committed descriptor files exist, but no current Wasm or source-bound receipt was established, and the mesh result does not prove a transpiler or descriptor current.

The supported graph-independent compile-only route is `repo cargo build --configuration=release --target=wasm32-wasip2 --packages=semio-hub-block-component 🌎️hub`. It compiles the package's Cargo closure in the shared store with locked dependencies and produces an artifact report, but it does not establish a current authored descriptor, browser transpilation or a published combined site. It remains subject to resource admission. No heavyweight action was started.

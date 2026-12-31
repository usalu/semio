# Compiler placement ingress audit

The repository store selector authenticates the original invocation with `issuedCompilerPlacementV1`, and only the registered selection imports, ensures and adopts the funded Darwin child. Its repository branch opens the `rust` partition and performs independent backend, case, reservation and workspace admission. The cache policy identifies separate `rust` and `darwinCompilerParent` partition declarations, but they share the repository lease namespace and host capacity, so separation of names alone does not establish independence of all recovery obligations.

Other owners do not yet propagate the selection consistently:

- `🏗️build/⌨️command/⚙️runtime/🟦️.ts` invokes registered lane ensure for the command's lane-demand schema after dependency preparation.
- `⚡️caching/📦️artifacts/📋️native-orchestration/📥️invocation/🛠️preparation/🟦️.ts` invokes the same ensure before compiler case admission and store opening.
- `🏗️compiler/📥️preflight.ts` prefers the registered child, and `🏗️compiler/🔠️case.ts` regards an adoptable funded lane as satisfying the early case check. Both can therefore describe a different store from the authenticated repository selection.

The lane ensure is not just a case check: it may repair a registered child, rebirth it, provision it and enter its parent settlement. It cannot safely be removed globally. Correct routing requires tests covering the actual issued invocation at each ingress, its selected partition and physical custody, and failures of both shared lease/host admission and selected-store case admission. The original owner must decide whether pending parent settlement is a global obligation or can be left pending while another partition is opened; a disjoint partition pathname alone does not prove that.

No storage, journal, mount, production source, or test was modified in this audit. A read-only `repo exec` request to inspect this file was cancelled while waiting for graph capacity; no graph or compiler build was started by it. The source inspection does not certify the descriptor route or settle the outstanding retirement.

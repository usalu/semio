# Topology browser module

The browser-linked BRep modules imported CommonJS topology.cjs, while topology.mjs was a stale implementation without collapsed-edge validation. The ESM module now contains the newer validator and exports its byte limit and functions; its declaration is topology.d.mts. BRep imports use the ESM module. The former CommonJS implementation and declaration were removed.

The topology fixture suite ran through Node with Ajv, accepting six solids and rejecting invalid topology; direct ESM import also accepted the cube and sphere fixtures. `repo test-file` rejected the existing .cjs test extension; `repo tools exec node` was cancelled while waiting for capacity. The repository typecheck was requested separately.

`repo typecheck --local` passed for topology.mjs and the BRep entry with no declaration drift or diagnostics.

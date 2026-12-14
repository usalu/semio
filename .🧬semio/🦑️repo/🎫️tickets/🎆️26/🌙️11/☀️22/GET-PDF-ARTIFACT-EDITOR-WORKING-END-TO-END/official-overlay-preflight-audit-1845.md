# Official Overlay Preflight Audit

`repo stage --help` documents `repo stage test <stage> -- <test-file>`, `repo stage typecheck <stage>`, `repo stage lock <stage>`, and `repo stage cargo <stage> -- <cargo args>`. These use a warm short-path copy-on-write machine-cache overlay of live plus the stage. There is no documented arbitrary-command stage operation. `repo land checkout <dir> <paths...>` records bases and stages the files; `repo land check <dir>` runs all gates without applying, but can include Rust checks and is not a cheap whole-launch preflight. `repo land --help` specifies this lifecycle.

`repo dev playground --help` documents the normal dev launch and no preflight-only flag. Therefore these interfaces do not establish an integrated execution of the actual launch preflight with combined candidate patches without potentially launching or building. No stage, preflight, or build was run. The independent four-case schema and prepared-selection checks are recorded in `official-metadata-candidate-1841.md`; they do not prove full launch readiness.

A failed attempt to invoke unregistered `rg` through the tool wrapper emitted an authorizer missing-export message, but cannot establish failure of the dev route; registered `python` succeeded subsequently.

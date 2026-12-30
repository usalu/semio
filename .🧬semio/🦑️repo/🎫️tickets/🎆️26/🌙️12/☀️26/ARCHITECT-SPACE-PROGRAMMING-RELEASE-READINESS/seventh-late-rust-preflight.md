# Seventh release late Rust owner preflight

The checked roots are the Semio presentation, model, document and animation member crates, Architect's program artifact and Architect hub/component. No definite production source-owner failure was found by this read-only preflight.

All 219 scanned non-test Rust files in these roots exist in seventh cut 4ac7b7ec2980 and are byte-identical to live. Every scanned explicit local Rust path exists in the cut (receipt 20261228T111829777Z-99052-xbh4sr). All 27 checked production package manifests and their workspace manifest match live; declared direct workspace dependencies and path-dependency manifests resolve in the cut (20261228T111912136Z-18555-zs5msp).

The four member crates' space-members macro uses direct job, value and artifact-reference crates declared in their manifests; its composition-admission reference is through the kernel's public reexport. The model member's local open helpers match the visible start-local API. The AST scan found two test-only missing imports, both excluded from release compilation (20261228T111642966Z-48345-rmw6t6; cfg evidence 20261228T111700919Z-56765-00w5v4):

- The Architect SQLite snapshot test imported the undeclared reactor-app crate directly. Live test source now uses the already-declared semio_plugin SDK's public __semio_dispatch_PluginApp reexport, exactly as the production Architect plugin does. The independent Rust AST/TOML check using the existing SQLite fixture failed before (20261228T112050629Z-64603-0fzspd) and passed after (20261228T112102662Z-70980-ud94ku). Frozen production files were untouched.
- The decisions register test under the architect-program-tests-3 crate uses semio_framework_value::ToValue but that crate's dependencies and dev-dependencies do not declare semio-framework-value. This remains a test-only wiring gap; no second change was made.

These are static source and manifest checks, not Rust typechecking, macro expansion, execution or proof of successful compilation. No build was started.

The remaining decisions test now imports the exact public `ToValue` trait through the crate's already-declared `semio_os_kernel` facade. The current kernel source explicitly reexports it from `semio_framework_value`; parsing the test package manifest verified the existing kernel dependency and absence of a direct value dependency (`20261228T114554305Z-46786-gkpa0c`, `20261228T114606223Z-47310-wkkbtt`). No production source, dependency or lockfile changed. Native execution is pending.

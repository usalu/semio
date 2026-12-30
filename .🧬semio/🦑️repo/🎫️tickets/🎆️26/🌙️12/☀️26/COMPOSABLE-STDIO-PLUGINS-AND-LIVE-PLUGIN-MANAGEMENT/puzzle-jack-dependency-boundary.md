# Puzzle Jack dependency boundary

Rewriting-inferences directly uses Jack schema for its snapshot and SQLite paths; the lower schema reexports the same Jack content, graph and snapshot owners. Layout’s direct Jack aggregate dependency was unused by its WASI source closure and its mounted demo test. Rewriting-model maps Jack errors through the lower Jack model.

Jack Semio content requires neutral graph exchange but no editor APIs. Its exchange module now has a standalone Jack workspace owner, reexported by the Jack editor, while Semio content directly depends on schema, model and exchange. Existing exchange tests remain mounted in their new owner.

Normal Puzzle component graph run 20261229T184306296Z-66685-iflwfc reports 1203 packages, 18303 edges, no graph findings, and no Jack editor aggregate. Run 20261229T184340380Z-70307-iom70m passes seven neutral source and boundary tests: exchange is 13 files / 26686 bytes / 538 lines and Jack editor is 24 / 193245 / 3057, each against effective 32 / 262144 / 4000. These scans defer compiler-generated inputs and use default WASI features. Rust compilation and behavioral tests are pending, as are coordinated Jack, rewrite and standalone content lock updates.

# Nested Test URIs

The immutable public frontend `1c738a96` reproduced the truncation in an isolated module. The explicit operand `repo://f/go/engine/s/d/a_test.go` returned exit 1 with empty stdout and `no bundle found for file go`. The first Rust assertion also reproduced the wrong file path as `pkg` when the expected selection was `pkg/s/d/a_test.go`.

The Rust and Go resolvers keep the complete file path after `f/`, including within a bundle selector. They recognize terminal `s/<section>` and `d/<kind>/<name>` suffixes, retaining the deepest section and the requested definition. A named filesystem entry takes precedence over a suffix interpretation. A witnessed directory cannot be mistaken for an extension-bearing file. The raw URI keeps the physical spelling of emoji paths and decodes the authored `%20` spaces. Synthetic snapshots can still resolve a recognizable file prefix when the whole spelling has no known file extension.

The Rust command uses bounded lookups of the explicit candidate filenames in the live repository. Its existing sparse bundle snapshot stays sparse. Only sections and definitions need source contents. The same Go resolver handles the recorded snapshot and live file ports. The Go retained path check continues through the normal workspace metadata APIs.

The independent Go CLI planner passed all 15 language-neutral vectors. The Go live fixture passed normal, section, definition, and bundle selections through a real `looks.go/s/d/a_test.go` path. The final Rust package run passed 58 tests with one pre-existing ignore. Its new live law proved that the sparse snapshot resolves a nested physical file’s `Alpha.go` section without walking the source tree.

The normally admitted public proof passed on immutable native frontend `20a7ecafbe841b55d8093e1a4e68397ae10daade872a282b49a639d502f7385b`. In the private dependency-free Go module, a plain nested file URI ran both selected tests in the literal `s/d` directory. The bundle-relative `Alpha.go` section ran only `TestAlpha`. The explicit definition ran only `TestBeta`. All three exited zero with empty stderr. The deliberately failing unselected test never ran.

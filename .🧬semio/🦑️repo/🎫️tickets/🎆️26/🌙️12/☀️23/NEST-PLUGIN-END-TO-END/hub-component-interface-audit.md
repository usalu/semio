# Hub Nest component interface audit

Read-only inspection of the current live source after the 3D assembly repairs found no actionable, source-proven interface divergence in the Hub Nest component root or its editor/viewer wrappers. This is not a compilation result.

- `🌎️hub/🧩️compositions/🪺️nest/🧩️component/🦀️.rs` invokes `plugin_exports!` with mounted policy, plugin function, and `NestApps`; the current macro in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📣️macros/⚛️wp4-reactor/🦀️.rs:550` accepts those three arguments.
- The Hub `NestApps` enum provides conversions for the registered 2D and 3D editor and viewer app types. The 3D wrapper imports the artifact crate’s own editor and viewer aliases; the 2D aliases match the 2D artifact root. The component registration delegates to the corresponding artifact and mutation registrations.
- Inspected Hub root and wrapper manifests declare the workspace dependencies used by these source paths. This inspection does not prove macro expansions, generic obligations, target-specific code, or the complete transitive dependency graph compile.

No managed build was started and no product source was changed for this audit.

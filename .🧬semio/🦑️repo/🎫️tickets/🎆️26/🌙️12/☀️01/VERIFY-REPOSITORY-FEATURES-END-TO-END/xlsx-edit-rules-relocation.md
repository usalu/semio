# XLSX Edit Rules Relocation

The editor-only snapshot edit rules and their existing law tests were moved from Base mutations into the Base editor. Base, strict, and transitional editors and clipboard now use the editor-owned module; the registered law points to the moved tests. The mutations crate exposes the seven required existing semantic projections through a grouped `edit_inferences` facade. The implementation and law assertions are preserved.

The Base editor package already declares all required dependencies, so no manifest or lockfile change was required. A scoped repository limit check reported the mutations test closure at 3571/4000 active Rust lines, with no limit exceeded. Nine affected Rust files passed a parser-only `rustc -Zunpretty=ast-tree` check; static checks verified the law path, imports, and facade symbols. A workspace search found no remaining `xlsx_base_mutations.*edit_rules` reference.

A native type-check and the registered edit-rules law suite remain to be run in the next managed seal; the parser-only check does not establish type correctness. No additional managed build was started.

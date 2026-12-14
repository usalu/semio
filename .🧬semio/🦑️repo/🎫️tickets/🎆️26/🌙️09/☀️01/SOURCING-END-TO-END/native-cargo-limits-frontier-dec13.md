# Native Cargo Limits Frontier

The current native Cargo ingress calls limits::boundary::admit with root, cwd, argument slice, a package-name resolver and cancellation. The restored boundary is publicly mounted and declares the matching arguments and Verdict; its selected package resolver calls the now-public package_manifest::manifests, whose input and output types match. The existing package_manifest::bind call is also declared.

The boundary imports its parent Crates, crates::walk, report::render and rust_closure; those modules are mounted and the referenced declarations have appropriate parent visibility. The closure Row exposes the fields the boundary counts. This narrow inspection did not establish another missing declaration. It does not evaluate macro expansion, full Rust typechecking, Cargo graph resolution or runtime behavior; the active native compiler is the authoritative check. No code or build action was taken.

# Evaluation Argument Owner

DIN capture exact-cargo-laws-9aulhI reported one E0425: live editor production code called the missing shared evaluation_args function. The existing command-args owner now defines it and its own LiveCommand parser delegates to it. The existing live-core wildcard export makes it available to live-editor without a new dependency. Missing and null arguments default to manual; malformed object, units and reason types are refused; the unit array retains order and duplicates.

Existing evaluation-args.json is used by native command-args and editor-wiring laws. The independent SQLite and source law evaluation-args-law.py was red in 20261220T214607702Z-60604-mwvdjt and green in 20261220T214627904Z-61052-ngxw3v. Pinned nightly rustfmt parsed the owner in 20261220T214638483Z-61273-5yvqkf. Native compilation and actual cross-platform source admission remain pending.

# CLI native verify entry

Installer cut `28ed4ca2e464` compiled the CLI library but its binary called the removed `run_native_root_hygiene`. The current public library owner is `run_native_verify`, which implements the root-hygiene route and native tool verification routes, with the same argument and root types and `Option<i32>` result. The binary now calls that owner after the unchanged repository consent gate. Existing language parsing, missing-root handling and exit results remain owned by the real verifier.

The edited binary source parsed successfully with the installed nightly rustfmt through the repository capacity/tool route. No native build or behavior test was launched; the subsequent managed installer must establish compilation and runtime behavior.

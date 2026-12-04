# Go repository executable ownership

The Linux preflight found that both `@semio-tech/repo-cli-go:build` and `@semio-tech/repo-client:build` declared the same platform executable directory. Reading both script entry points confirmed that both built the same Go command from the same package and selected the same artifact path.

The Go target now owns the executable build. It depends on the client entity-kind generator. The client build remains the public aggregate target and orders the Go target without invoking a second compiler. The dev target reaches the same prerequisites through that aggregate. The duplicate build route and its imports were removed from the client script.

The targeted check failed before the change with two declared writers. After the change, the production graph laws and an independent SQLite traversal both identified a single writer, with entity generation reached before Go compilation. The direct full workspace graph audit covered 4,144 targets and 2,126 edges. It reports 17 errors and 3 warnings, with no overlapping-output finding. The prior Linux preflight reported 18 errors and 3 warnings. The ordinary prototype client build was started and is still capturing its source snapshot.

The current full graph report names 13 missing Stdio preparation targets, one unregistered Stdio conversion preparation, one undeclared Remodel result, and two overly broad output declarations. The narrow Stdio preparation script is owned by a different directory from the two legacy target declarations in the broad crate manifest. The graph law resolves ownership from the script's directory. The preparation implementation records exact output paths, including generated Rust and rewritten Cargo manifests, so moving these targets also needs an accurate output inventory.

## 3 December native stdio smoke

The ordinary Go aggregate exited after its project graph answered, without a usable executable result. Direct Go from the MCP module reported no Go files because the authored taxonomy lives in package-owned subfolders. The fallback reused the repository's existing canonical Go overlay plan with the installed compiler and wrote the result into this ticket. It compiled the real MCP and native CLI entry point. The executable is 19,338,240 bytes, SHA-256 `ab453d713d80813c265218014b1e31efc4f3de2f8eaea0500c6fb7bf017b29c1`.

The exact executable started on actual stdin and stdout, negotiated MCP 2025-11-25, listed 64 tools and nine resources, and served the real `repo://build-surface` resource. The independent Python and SQLite check verified message IDs, protocol, listed resource identity, and nonempty returned contents. Both programs exited zero. The test did not invoke repository mutation tools and does not establish that the normal aggregate can publish the executable.

## Native terminal entry points

The same exact fallback executable passed actual English and German `--help` invocations without stderr. The German description was rendered in German. Its ordinary read-only `goal list` invocation selected the real checkout and returned 202 lines with exit zero. The public aggregate producer has still not published a verified executable.

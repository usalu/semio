# Repository technology and bundle discovery

The empty bundle list came from discovery looking for technology README files one directory below the repository root. The current repository declares the `repo` technology in `🧰️framework/🛍️products/🦑️repo/README.md`. Its command line, MCP and codebase modules sit inside the technology's `🔨️modules` group. The root npm workspace list declares packages used by the build system.

Rust and Go discover technology declarations through physical product, module and plugin groups. Module, artifact and site group members contribute separate bundle roots. An explicit nested technology owns its own bundles. The resolver applies direct project or package metadata and skips package, schema and test containers when identifying grouped bundles. Existing root declarations keep their ordering and naming rules. The Go client now consumes the codebase module's rooted inventory and refreshes the bundle resource when asked.

Each Rust codebase handle lazily indexes normalized bundle roots and technology names in an immutable snapshot. Lookup checks path ancestors from deepest to shallowest and keeps the first record for equal roots. File and folder projection gets the owning ID from borrowed records. Each MCP read opens a fresh codebase context so the next request can observe a completed edit.

## Verification

- The real checkout returned 193 bundles over native MCP stdio. The repository CLI, MCP server and codebase module all had the declared repository technology and their physical module roots.
- One live stdio session read the shared fixture and then observed an atomic technology README rename on its next resource request.
- The Rust and Go fixture checks exercise namespace groups, an explicit nested technology, direct project metadata, slash normalization, prefix collisions and workspace packages outside the bundle set. Ajv validated the fixture and the independent YAML library decoded the declarations and MCP response.
- Rust passed 31 codebase and three filesystem GraphQL tests. Go passed 18 codebase and 130 GraphQL tests and subtests. The Go client compiled with its generated entity declaration projection in the ticket build area.
- The reusable process proof is `verify-bundles.py` in this ticket.

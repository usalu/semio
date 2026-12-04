# Repository source inventory

The Rust repository walker now supplies metadata directly to the complete and paginated MCP file and folder resources. A directory-scoped request opens that subtree. A continuation skips subtrees preceding its exclusive component-wise path cursor. Listings skip symbolic links, obey the checkout’s ignore rules and check cancellation during directory visits. File listing no longer reads source bodies, counts lines or parses definitions. The ordered matcher indexes mandatory literal bytes while preserving rule and negation precedence.

The complete resources keep their original response shape and sorted metadata. When the serialized response would exceed the transport bound, both native implementations return MCP error -32001 with the appropriate paginated URI. This bounds accumulated output even when a client asks for the entire checkout.

## Verification

The official MCP SDK compared Go and Rust over separate stdio connections. Four source files and three folders matched exactly in a small checkout. With 3,500 additional sources, both implementations refused the oversized complete resource and returned a usable bounded page. The shared path corpus also exercises excluded files, empty folders, scoped walks, cursor continuation and cancellation.

On this macOS checkout a 64-row root page took 299 ms for files and 122 ms for folders in an optimized Rust process. The full-resource size refusal took 1,615 ms for files and 864 ms for folders. These are individual live measurements on a changing shared checkout. The previous whole-file implementation did not finish within the 45-second measurement window. A separate 15-pair process-start measurement gave median optimized times of 4.77 ms for root help, 4.38 ms for run help and 4.89 ms for ticket help.

The retained checks are [SDK parity](verify-fixed-resources.mjs), [path fixtures](verify-path-inventory.mjs), [resource timing](measure-resources.mjs) and [command startup timing](measure-routing.py). See [pagination](mcp-path-pages.md) for cursor validity and continuation behavior.

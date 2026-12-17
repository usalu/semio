# Replication Original Frame Imports

The held cut `4e64bfcfff32` and the live tree have byte-identical replication facade and frames entry files. The facade reexports `OriginalErrorCode` and `original_socket_witness`, but neither has a Rust definition in the live repository. This is not a moved import.

The original wire schema and preexisting independent binary fixture define retrieval messages. A draft frames implementation was reversed after review showed that it would break exhaustive native actor and Hub matches while the original socket prototype is unmounted. All four touched frames files were verified byte-identical to the held cut after reversal. No definition or consumer of the socket witness or complete upload wire contract was found. The schema and fixture remain untouched.

Managed `repo cargo ... check -p semio-framework-replication-frames --lib` refused before compilation with `stale-binary-contract`: the installed repo cannot read the newer tool registry and reported a background reinstall. The managed test-file attempt was cancelled after the draft decoder changed, because its snapshot was stale. No draft Rust implementation remains.

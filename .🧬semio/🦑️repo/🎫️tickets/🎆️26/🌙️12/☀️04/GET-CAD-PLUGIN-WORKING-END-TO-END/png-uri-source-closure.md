# PNG URI Source Closure

The current PNG encoder declares both `🎟️uri/🦀️.rs` (`PngUriWork`) and `🎟️bridge/🦀️.rs` (`PngDataUri`, `RasterUriWork`), but neither source exists. Both declarations are new in the live diff. Existing newly added tests define some `RasterUriWork` behavior (funded PNG-to-data-URI turns, retained source and cancellation), but the standalone `PngUriWork` interface and full bridge protocol are not defined by the schema or callers in the available tree.

No matching file was found in the accessible held/sealed captures or reachable HEAD path history. `repo replica restore --dry-run` returned zero candidates for both files, and the replica conflict inventory had no entries for either path. A compiler selecting the current encoder will therefore refuse at the first missing module and then the second.

No source was altered: creating speculative public APIs or suppressing the new declarations and tests would lose or invent feature semantics. The authoritative author implementation or a complete schema and contract is needed for a faithful repair.

# Retained command compile failure

The observed E0432 came from a public re-export of `published_reducer_fault`, which had no definition or runtime caller in the live tree. The production retained job publishes through its owned `fault_publication.advance_from_fault` path. Removed the orphan export and updated the companion test to check the existing `reducer_fault_detail` bounded wire with the same multi-byte inputs and JSON oracle.

A source search confirms no dangling references remain. No Cargo build or test was started; `repo test-rust --dry-run` is not a supported option. Actual compilation and the companion test remain to be verified in the managed pass.

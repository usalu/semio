# Typed operation source boundary

The descriptor rejected the captured `semio-plugin-instance-typed-ops` at 262,537 bytes over its 262,144-byte boundary.

The pure publication frontier witness and stall counter belong to the existing direct `semio-plugin-retained-command-operation` dependency, which defines the mounted operation and its stage. They were moved there without changing their bodies, limits or dependencies; the existing fixture-based stall tests remain at the typed caller and import the same function. The caller source shrank from 20,787 to 19,666 bytes.

The actual source reader reproduced 262,537 bytes across 14 files on the old cut and measured 261,416 bytes across 14 files in the live WASIP2 profile (run `20261227T083401204Z-70962-9sqt0v`). The destination source is 108,901 bytes. No Rust compiler was started by this task; the restarted component build is the integration proof and must verify the direct owner helpers compile.

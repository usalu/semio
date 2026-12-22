# Shared-root macro duplication

The later live projection parent acquired a byte-identical exported `shared_typed_root_projection` macro while its child still carried the previously restored definition. The managed descriptor therefore failed E0428. Removed only the duplicate child block after checking it was identical to the parent; retained the parent and all newer projection contracts. Existing shared-root and typed-root tests still invoke the public export.

The owning projection manifest passes `repo limits`. No compiler or Rust test was started; managed descriptor compilation must verify the live cut.

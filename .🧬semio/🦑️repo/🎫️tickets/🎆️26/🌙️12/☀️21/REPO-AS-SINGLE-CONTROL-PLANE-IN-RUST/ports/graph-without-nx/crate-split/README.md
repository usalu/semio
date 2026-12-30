# 🧱️ Split of `semio-framework-repo-graph-producer`

The crate was over its source boundary (409,993 of 262,144 bytes, 35 of 32 files, 6,342 of 4,000 lines).

Apply from the repository root, in this order, with `patch -p1`:

1. `crate-split.patch`: the split.
2. `assemble-repair-on-split.patch`: the assemble repair on the split layout. It replaces `../assemble-repair/assemble-repair.patch`.

| Folder under `🏗️build/🕸️graph` | Crate | Lines | Files | Bytes | With repair |
| --- | --- | --- | --- | --- | --- |
| `🧱️native-stage` | `semio-framework-repo-graph-native-stage` | 903 | 4 | 51,591 | the same |
| `🎯️input-precision` | `semio-framework-repo-graph-input-precision` | 912 | 3 | 54,462 | 975 lines, 59,744 bytes |
| `🚚️input-inference` | `semio-framework-repo-graph-inputs` | 1,869 | 14 | 133,873 | 1,871 lines, 133,997 bytes |
| `🏭️native-producer` | `semio-framework-repo-graph-producer` | 2,661 | 15 | 170,691 | 2,723 lines, 174,153 bytes |

Counted with `limitsMeasureCrateV1`. Not compiled, not tested.

Dependencies point downwards: native-stage, then input-precision, then inputs, then producer. No path is re-exported for the old names: `repo-cli` takes `manifest` and `native` from the native-stage crate, and `script_basename` moved from `targets` to `native`.

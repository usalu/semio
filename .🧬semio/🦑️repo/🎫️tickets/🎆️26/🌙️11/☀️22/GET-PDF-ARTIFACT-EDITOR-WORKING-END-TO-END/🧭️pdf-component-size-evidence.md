# PDF Component Size Evidence

The observed component is 588,894,441 bytes, above the 536,870,912-byte validator bound. The embedded core module name custom section accounts for 299,154,967 bytes; removing it alone would leave approximately 289,739,474 bytes.

`🖨️describe/🏭️fresh-component/🟦️.ts` requires the model receipt digest and byte length to match the exact retained compiler artifact. A post-link rewrite therefore needs a provenance contract change; rewriting only the staged bytes would invalidate that evidence.

A PDF component-specific build script could pass a WASI-only linker option while preserving exact artifact binding. However, `--strip-all` must not be adopted until an independent component fixture establishes that required ABI and provenance custom sections survive; its behavior has not been verified here. The PDF component now scopes `--strip-all` to its WASI cdylib and explicitly retains `target_features` and `producers`. Actual component ABI and section verification remain pending.

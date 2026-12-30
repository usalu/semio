# Mounted panel refresh audit

The held Wasip2 build lacked two `ArtifactApp` trait methods. Both methods are present in live source, and `EditorApp` delegates them to `ArtifactEditor`. Existing tests exercise matching instance and panel ownership, queue capacity, and cancellation. The scoped admission enqueues a partial panel-body scope before acknowledgement. No production override was found in the GIS, Stdio, or plugin framework trees; trait defaults are idle. No duplicate build was run; a fresh production capture must verify compilation.

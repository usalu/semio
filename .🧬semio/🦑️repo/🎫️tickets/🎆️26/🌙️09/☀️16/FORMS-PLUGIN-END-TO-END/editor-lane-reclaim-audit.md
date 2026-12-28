# Editor compiler lane reclaim

Editor owner `20261226T211228307Z-40434-w5ltwu` logged its compiler build directory as `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u/l/p668967` (filtered read `20261227T020735641Z-22151-acx7qw`). A current direct metadata check found that exact lane absent, ENOENT (`20261227T020749833Z-22751-030gr3`); identifiable reclaimable bytes from that lane are zero.

The live lease registry shows the containing fixed compiler image shared-held by the current NodeGraph and descriptor owners, with their own active cargo custody. The published Editor Wasm artifact is separate. Neither an idle image nor a safe scoped retirement command for the absent Editor lane was established. No files or owners were changed.

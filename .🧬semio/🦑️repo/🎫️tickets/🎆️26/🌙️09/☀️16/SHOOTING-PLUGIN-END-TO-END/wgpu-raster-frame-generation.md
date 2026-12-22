# WGPU raster preparation generation

The rebuilt renderer completed transaction 18 after accepting both GLBs. Frame preparation reported a terminal result with complete=false. That trace is emitted only after the worker acknowledges a terminal result. Yielding work takes the earlier resume branch. The browser then lacked a fresh presented frame for its next inspector action. [Browser transcript](🗑️generated/browser-wgpu/console.txt)

The frame transaction binds a raster producer to the preview generation. The preparation worker runs under the original operation's business generation. Passing the business generation into the producer's presentation guard could fault as soon as the SVG preview began submitting raster pages. The fix passes the input preview generation while retaining the business validity checks. The GPU uploader independently compares the raster page generation with the packet preview generation.

The native regression covers different valid business and preview generations, stale raster rejection, and stale original business rejection. The fixture also passed an independent lightweight JavaScript check. The native regression and the refreshed end-to-end browser route still need execution.

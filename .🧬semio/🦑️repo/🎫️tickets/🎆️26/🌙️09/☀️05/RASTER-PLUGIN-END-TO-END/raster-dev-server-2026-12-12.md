# Raster WebGPU Manual Test Server

The managed Vite dev server is listening on [Raster Demo](http://127.0.0.1:6161/?plugin=raster&renderer=wgpu&example=demo). It remains running for manual testing. Repo run `20261212T173346100Z-3875-pxxb4f`.

The local cache images needed to be remounted. HTTP checks returned 200 for the page, boot bundle, worker scripts, fonts, and Raster receipt. The renderer and Raster guest served the exact binary hashes from the accepted Browser build in `20261212T173525860Z-5162-8dcxz0`. The server uses those verified cached artifacts.

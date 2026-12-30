# React host model cache linkage

Current `🔌️host-ports/🟦️.tsx` imports `./📦️model-cache/🟦️.ts` and `./📦️model-cache/🧊️estimate/🟦️.ts` on lines 1–2. Both exact targets were absent at 05:55 UTC. It constructs DecodedModelCache for GLB at line 92 and calls estimateModelBytes at lines 213 and 558. Search of the UI authored sources found no other definitions; filtered nearby ticket notes did not identify an owner. No substitute, placeholder or duplicate release build was started.

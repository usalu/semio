# Graph Catalogue Export Failure

The terminal owner reported that the named export requireBuildCatalogueNoticesV1 was absent from the graph contract after three exit-75 retries. Current live source is coherent: graph/📜️contract/🟦️.ts line 70 exports the function, and graph/📥️load/🟦️.ts line 55 imports the same name. The live contract SHA-256 is 809a446459f638517722a1e9be4faec84f55412badd34517e6aa52f477f1a075; the loader SHA-256 is 0136b15b91fd82ff32cfa31461daaa531fc41a66a20c3946813e344f0c1906b6.

Fresh Bun imports of the actual live contract and actual live graph loader succeeded. The contract export was a function and accepted an empty notices array; the loader exposed loadBuildGraphV1. No source was changed and no release was launched. The exact source bytes loaded by the failed worker were not established: old or mixed capture is a plausible explanation, not a proven diagnosis.

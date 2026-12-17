# WASM Component Startup Investigation

The OS MCP stdio launcher returned a JSON-RPC initialization response from its warming gateway. The backend did not become ready in the observed window while publication checks and host capacity admission were active.

The Note and GIS native component build uses `wasm-build.sh`: one Cargo job, isolated generated build and target directories, and retries on exit 143. The first offline attempt required missing Cargo packages; after the online fetch, the offline build compiled framework dependencies but was terminated with exit 143. Disk had 32 GiB available and macOS memory pressure reported 78% free when checked. Component publication and the reported Note wire-loan failure have not been verified.

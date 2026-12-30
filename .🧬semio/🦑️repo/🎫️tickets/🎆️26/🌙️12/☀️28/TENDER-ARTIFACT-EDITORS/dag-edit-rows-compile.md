# DAG edit rows compile blocker

The WGPU graph renderer called two methods missing from the DAG host. The host now journals palette insertions and selection deletions when the scene declares the corresponding capability. It converts palette drop locations to world coordinates and records stable node and synapse IDs. The same journal now handles a wire released on free space when the scene declares a compatible port for the new node, as required by the shared graph edit fixture.

The locked renderer graph library check passed. All five native DAG marks tests passed after correcting the test fixture's relative path. The browser implementation passed nine assertions against the same palette, wire, and deletion fixture when run directly with Node.

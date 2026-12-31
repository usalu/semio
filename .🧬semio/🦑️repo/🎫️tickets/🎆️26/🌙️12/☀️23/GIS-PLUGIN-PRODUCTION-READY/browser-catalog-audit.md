# GIS browser catalog audit

`selectProductionBrowserComponents` rejects a session component when its identity is absent or repeated in the inventory, or its module URL differs from that inventory’s exact role and directory route. The selector and deployment route helper match source snapshot `f578075b079b`.

Map and Terrain Vite configurations currently use `specificOsDevBuildInventoryV1()` and provide neither a local inventory reader nor a local catalog consumer. The plain browser build therefore requires the canonical generated catalog to include the current GIS identity. The local-site path is a separate explicit contract: both hooks and a corresponding staged projection and session consumer are required, as demonstrated by other variants. If that path becomes a GIS requirement, test exact staged route admission and rejection of mismatched identities in both configurations.

No source was modified and no build was started by this audit.

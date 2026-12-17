# Dashboard Dev Catalog

The dashboard derives a Dev entry for each row in the generated playground catalog. Its launcher passed the process environment through without selecting the workspace publication. With no `SEMIO_PLUGIN_CATALOG`, native inventory read an empty catalog.

The launcher now uses the same catalog preparation as `dev playground` for workspaces with a registered catalog provider and passes the resulting path to the native process. The preparation uses the existing receipt and refreshes the publication when required. An explicit catalog selection takes precedence.

The managed Bun regression passed all four neutral fixture cases and 13 assertions. The independent SQLite check agreed on explicit selection, no owner registry, an owner registry without a provider, and an owned catalog. The current projection has 158 unique variants across all 49 standalone plugins, including Process3D. The 26 remaining plugin records are extensions. Both catalog projections contain the same 158 variants, and each variant contains the plugin identity and both development ports required by dashboard inventory.

Verification covered the launch environment and the live catalog. The interactive dashboard was left unopened under the repository instructions.

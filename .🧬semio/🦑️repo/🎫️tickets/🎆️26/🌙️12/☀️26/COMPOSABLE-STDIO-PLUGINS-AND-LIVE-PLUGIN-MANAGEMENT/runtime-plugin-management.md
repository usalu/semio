# Runtime plugin management

In Marketplace, locate the group by tag and choose Load, Reload, or Unload. A loaded plugin joins the resident roster with its declared prerequisites. A reload prepares the selected packages and checks their dependencies and current owners before publishing. Unload withdraws dependents before their prerequisites. Active documents, resident actors, and plugins outside the selection can keep their dependencies in use, depending on the host. Browser WGPU withdraws a scoped group in one registry change and schedules owner disposal afterward.

The standard groups are `stdio`, `spreadsheets`, `video`, `semio-artifacts`, and `3d-artifacts`. The stdio foundation and twelve format plugins each publish their own descriptor. A new plugin joins a group by declaring its tagged membership and explicit versioned dependencies in its component manifest and publishing the resulting descriptor pair through the standard component tooling.

A Browser WGPU embedder can issue `hubPluginDiscovery` in its mount options with the permitted plugin IDs. Refresh Hub list shows matching verified modules. Hub groups uses the captured generation for its actions. Refresh clears the previous snapshot and publishes the new list once verification finishes. At publication, the host revalidates the captured snapshot and grants the exact affected IDs. Scoped retirement can be cancelled while waiting for that grant.

A Hub group unload selects active plugin IDs from the authorized tag in this mount. This can withdraw an earlier resident of the same ID after a Hub generation change. Independently installed Store extensions use the local group controls.

A trusted Hub catalog publication is staged and verified before the current pointer changes. A running Hub reads the protected pointer, prepares the selected generation, and swaps the generation under its publication lease. Existing document sockets receive a reconnect signal and obtain a fresh document open plan. The currently verified catalog drives module discovery and readiness. Native Hub and Browser release verification are tracked in [Managed verification runs](verification-runs.md).

WGPU Marketplace bulk unload reports the members it keeps loaded for active documents, actors, or surviving dependencies. The other members retire in reverse dependency order.

A prepared or ordinary loopback Play server with an issued local Hub session supplies the browser's discovery scope from its verified playground roster. Refresh Hub list shows the published modules whose exact prerequisite closure fits that roster. Refresh also rereads the ordinary live Play roster. A prepared Play launcher stays bound to its received cut. An owning embedder can replace or withdraw its issued scope without restarting the WGPU renderer.

# PDF dependencies in the Raster component

The Raster 1.7 serializer only uses the typed PDF snapshot and byte encoder. The existing `semio-s-artifact-stdio-pdf-io-export` façade reexports the concrete v1.7 snapshot from `semio-s-artifact-stdio-pdf-snapshot-2` and mounts the shared v1.7 export source. It also exposes the existing import codec from the mutation-family package.

A version-aware reachability comparison of `🌎️hub/Cargo.lock` replaced only the Raster formats package’s dependency on the broad PDF artifact with the export and snapshot packages. Both reachable sets were identical before and after the hypothetical change: 1,304 packages for `semio-hub-raster-component` and 1,092 for `semio-s-artifact-raster-raster-io-formats`. Semio Image PDF export and the Semio Drawing PDF reader still pull in the broad PDF artifact. The exact dependency comparison ran as `20261229T202514901Z-90505-xf6d35`.

Replacing all three edges hypothetically removed 33 lock-graph nodes and added zero, leaving 1,271 and 1,059 respectively (`20261229T202555014Z-92546-jfjim2`). The dropped nodes include PDF viewer, page editor, presence, save, and test fixtures. These counts include the edges stored in the workspace lock and make no claim about active target features, bytes, memory or build time. The two Semio owners use the same snapshot façade and the existing PDF encoder or decoder directly. Changing the Semio contracts requires verifying the corresponding byte/diagnostic paths and updating the dependency records in the separate affected workspaces. The tracked lock inventory includes workspaces for the hub, Raster, Stdio Semio, and numerous other plugins.

The source and lockfiles were left intact. The direct Raster edge alone has zero measured effect on component reachability.

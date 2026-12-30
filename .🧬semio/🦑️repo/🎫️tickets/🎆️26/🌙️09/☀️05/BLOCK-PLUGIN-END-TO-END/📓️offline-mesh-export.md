# Optional offline Block3D mesh export probe

Ticket `🧪️offline-mesh-export.ts` imports the existing local triangle through the actual File → Import Mesh chooser, waits for the projected mesh, opens the Artifact panel if needed and selects the imported representation row. It then sets the browser context offline and checks `navigator.onLine` before its first export. For GLB and OBJ it invokes File → Export Mesh or Block File, selects the corresponding actual Format option, downloads the result and uses Three.js to check that the imported triangle occurs in its geometry. A finally block restores online state. Existing export declarations describe the shown representations, so the geometry check requires the selected triangle to be present rather than asserting no other visible representation was exported.

Run against an already served loopback candidate with `SEMIO_OFFLINE_MESH_EXPORT=1 bun 🧪️offline-mesh-export.ts <loopback-origin> chrome`. The opt-in is not wired to the strict qualifier. `--self-check` verified the OBJ and GLB geometry oracle and rejected a different triangle (`20261229T193800785Z-1913-xm2abx`); this was not a browser or mounted release test. No mounted run was started because repo capacity reported negative 1,366 MiB headroom, 14 active grants and three queued requests. The mounted command/menu, representation selector, download and offline behavior remain to be proved on a candidate.


## Mounted proof on the installed Pages build

Chrome opened Block3D, picked the neutral triangle through the actual asset chooser, and waited for the elected representation ID in the World. With the browser context then offline, the first GLB export and the following OBJ export both downloaded. Three.js found the original triangle in both exports (20261229T201456801Z-86165-s59pok). The Pages receipt stayed 44f51827c0fa402ede5baa99e4e4b5fbbfe20c8a4ff7be0e6afd4b970f2e3b1d.

The probe exports the visible World without changing selection. It checks the imported geometry rather than a menu status or a file name. Earlier artifact-panel selectors stopped before export and did not measure offline behavior; details of that diagnostic are in 20261229T201253388Z-63689-launt9.

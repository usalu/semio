# World3d optional hover publication

Remodel's world is domainless because its `worldPick` action selects recovered cameras; binding the existing `assets` domain would route picks to `interactionSelect` instead. The mesh instance/component hover is painted in `WorldInstanceLayers` locally. Remodel does not declare or consume `setHover`, so the renderer now checks the manifest before publishing that optional domainless action. Domain-bound `interactionHover` and declared `setHover` actions remain intact.

The focused `hover-capability.test.ts` passed five cases under the pinned local Vitest runner and jsdom, including local instance paint with publication enabled and disabled. No Cargo build was run. The release needs a shell bundle rebuild, not a guest WASM rebuild.

## Overlay onto pinned checkout

All paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/`. The pinned copies of `🌐️World3dHost/🪟️window-view-store/🟦️.tsx` and `🌐️World3dHost/👇️hover-and-placement/🔸️handle-component-hover/🟦️.ts` differ from live only by this fix; they may be copied whole after rechecking.

The other two files contain unrelated live changes; apply only these edits to the pinned versions:

1. In `🌐️World3dHost/👇️hover-and-placement/🔶️active-utility/🟦️.ts`, add `useContext` to the React-port import and import `World3dHoverSyncContext` from `../../🪟️window-view-store/🟦️.tsx`. At the start of `useActiveUtilityState`, add `const hoverSync = useContext(World3dHoverSyncContext);`. Inside `publishHover`, retain the `interactionHover` and `worldVortexHover` branches unchanged; replace the final `return dispatchSettled(...)` with `if (hoverSync) return dispatchSettled(...)` followed by `return undefined;`. Add `hoverSync` to that `useMemo` dependency list.
2. In `🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx`, add `allowsWorld3dHoverSync` and `World3dHoverSyncContext` to the existing World3d window-view-store import. Beside `const cameraSync = allowsWorld3dCameraSync(session.app);`, add `const hoverSync = allowsWorld3dHoverSync(session.app);`; beside the corresponding spawned-app camera check add a locally scoped `const hoverSync = allowsWorld3dHoverSync(spawnedApp);`. In each of the three existing `World3dCameraSyncContext.Provider` scopes, wrap its existing children in `<World3dHoverSyncContext.Provider value={hoverSync}>` and its matching closing tag. This covers the spawned, primary and extra window paths.

The new fixture and test are under `🌐️World3dHost/🧪️tests/🧫️fixtures/hover-capability.json` and `🌐️World3dHost/🧪️tests/🧩️component/hover-capability.test.ts`.

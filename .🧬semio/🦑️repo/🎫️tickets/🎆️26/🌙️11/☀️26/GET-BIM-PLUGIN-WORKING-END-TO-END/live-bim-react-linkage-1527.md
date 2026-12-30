# Live BIM React linkage at 15:27

The owned `linkDistributionEntry` harness on the live BIM entry examined 2,320 modules and refused in `20261227T152657639Z-71370-k5wsyq`. The canonical React renderer entry independently examined 2,310 modules and reported the same problems in `20261227T152732143Z-72916-w9l89n`. No missing paths were reported.

- `🗺️WorldTerrainLayer/🟦️.tsx`: missing `WorldTerrainCompass`, `WorldTerrainCompassFlight`, `WorldTerrainHud`, `WorldTerrainReadoutLine`, `WorldTerrainWaterControl`, `createTerrainCompassStore`, `createTerrainReadoutStore`, and `useTerrainWaterV1`.
- `🗣️Interpreter/🗺️element-host-registry/🟦️.ts`: missing `interactionDomainSelectionV1` and `subscribeInteractionSelectionV1`.
- `🌐️World3dHost/🖼️picture/🟦️.ts`: missing `useWorldPictureRequest`, already assigned to the renderer worker.

Both checks observed the changing live tree, not a held source cut. They are linkage checks, not a build or browser acceptance.

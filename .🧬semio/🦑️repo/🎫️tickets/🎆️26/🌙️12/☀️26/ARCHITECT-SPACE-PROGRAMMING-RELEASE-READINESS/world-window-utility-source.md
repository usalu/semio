# World3d window utility source

World3d scene-lanes imported the missing useWindowUtilitySourceV1. The input-order viewport owner now provides a render-time source subscribed to the matching surface register, with the established resolveWindowUtilityV1 fallback and committed-generation semantics. Existing Board and Canvas input-time access is unchanged.

The focused React/jsdom test for surface matching, subscription settlement, explicit clear and surface change failed on the missing function at receipt 20261228T090831214Z-60614-kgdd8s. It and the existing 2D replay test both pass at 20261228T090859082Z-61997-c06i1e. The existing language-neutral fixture and independent SQLite/Ajv oracle passed 19 assertions at 20261228T090922267Z-63350-hjibfd. No full renderer build was run.

The separate Paint preview retained audit found that cut 6867359dee1c had the same generic PendingPictureV1/showPendingImportV1 exports, not the Paint-specific or target-context exports. Shell window providers require shell and plugin/app/instance/window owner while Paint calls for camera, locale and layer projection. Handover owns that repair; the signatures do not support a simple alias.

## Direct register writes

The later World3d multi-touch fixture consumer revealed that a versioned register can change without an active-input settlement. The prior source subscribed only to settlement and a real register write left the rendered utility stale. The new focused React case failed with pan after an erase write at receipt 20261228T091540572Z-84802-zxwq8h. ActiveInputCellV1 now optionally exposes its existing value subscription and windowInputReadersV1 listens to both value writes and settlement, releasing both subscriptions together. The direct-write, settlement and existing 2D replay cases pass at 20261228T091602852Z-86178-03i5ol.

The previously absent World3d test fixture window-utility.json was reconstructed from its consumer with independent pane, app and clear transitions using an exclusive create. Its multi-touch suite also imports the missing scene-refs side-effect helper; no exact copy was found in accessible retained cuts and Handover owns that independent recovery. The fixture has not yet been exercised in that suite.

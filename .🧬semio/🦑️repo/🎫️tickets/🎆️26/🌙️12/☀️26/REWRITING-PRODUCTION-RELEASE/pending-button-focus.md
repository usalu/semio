# Pending renderer button focus

The incumbent browser trace shows the native button losing focus when its local pending state applies the disabled attribute (`20261227T033611560Z-15259-dynuxs`). The retained React renderer keeps the local pending button focusable, sets `aria-disabled` and `aria-busy`, and uses the existing loading border. Its existing duplicate-activation guard stays in force. A disabled live declaration still uses the native attribute and refuses activation.

The altered focus and ownership laws failed in four cases before the implementation (`20261227T033925931Z-24003-tubl5r`). All six focused tests passed afterward (`20261227T034015309Z-51247-x2qtpo`). An independent Chromium probe confirmed layout focus and accessible disabled state, blocked a repeat activation during pending, and accepted Enter after settlement (`20261227T034029480Z-59626-f9e7jr`). The neutral Chromium probe did not mount the React app.

The full renderer verification passed 244 tests across seven suites (`20261227T034727234Z-21071-n5zws5`). Match-navigation browser acceptance still requires the fresh release. The product preview may legitimately disable controls when their semantic inputs go stale; this change is confined to the renderer's local command promise.

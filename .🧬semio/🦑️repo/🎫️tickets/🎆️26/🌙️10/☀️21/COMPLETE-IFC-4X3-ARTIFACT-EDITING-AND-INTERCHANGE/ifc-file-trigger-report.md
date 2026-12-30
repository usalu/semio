# IFC file chooser localization

The staged R130 responsive audit `20261228T114824667Z-8642-nqlgez` showed that choosing German in the editor still left the browser's English “Choose File” control visible beside the localized label. The R131 markup proposal makes the existing localized label the visible trigger, visually clips the native control, transfers its keyboard focus ring to the visible label and reflects disabled state without a second tab stop. The native chooser still owns activation, user file selection and the IFC/IFCZIP accept list.

The Chromium test fixes the browser to en-US, then selects the application locale explicitly. It failed as expected on R130 at the visible native control check in `20261228T115026335Z-21004-iavbqj`. The markup-only test proof inventory `7c0cdb26ced1eafc051ba3c0cc20f3828b2f6ed1e3b72b36b635431a98f81151` (`20261228T115103387Z-25018-rxky2s)) passed the test in `20261228T115108971Z-25469-9f6sw5`. The test uses an actual Chromium file chooser event for the visible-label click and keyboard Space, verifies the same native input in both cases and checks the selected IFC reaches the editor. Its two viewport and locale cases cover English desktop and German mobile with an English browser interface.

The localized trigger is a ticket overlay pending the combined authenticated R131 build and normal-source reproduction.

Exact R131 is staged in Pages and reproduced from the ordinary source tree. The 71 browser regressions, 693 assertions and eight focused sections passed (`20261228T120015612Z-66125-ny3rth`). [R131 ledger](./ifc-poc-milestone.md#proof-build-r131)

Stock Firefox 162.0.1 authenticated and passed exact installed R131 in `20261228T120843805Z-96666-7lwgq4`. It verified the English and German file labels and visually clipped native control, then opened the pinned IFC through that same native input. The run also passed wall and slab dimensions with exact undo and redo, numerical column refusal, GlobalId inspection, slab recess and wall opening. Actual native chooser activation by a pointer and keyboard is covered by the Chromium file trigger case.

# i18n check-fields schema

The existing staged arguments UI `🏛️ShellHost/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx:325` uses `ui.common.checkFields` as an accessible status label. Both English and German runtime bundles already supply it, and the WGPU shell also owns the same translated vocabulary. The missing `readonly checkFields: UiLabelValue` was added to the `UiTranslationSchema.common` declaration in `🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx`, preserving those genuine fields rather than deleting translations.

Focused strict TypeScript before the fix reproduced both TS2353 errors in `20261230T083301455Z-67042-wh4brd`; the same check passed after the change in `20261230T083315584Z-72138-9cylc5`. This is a focused configuration/type closure, not a full release build or browser test.

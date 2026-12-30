# 🧭 Panel overflow translation schema

`🧰️framework/🔨️modules/🖱️ui/🧱️elements/📚️I18n/🟦️.tsx` owns `UiTranslationSchema`; added `tree.tabsAll: UiLabelValue` beside the existing tab navigation labels. English and German values already exist in `🌐️i18n/🧭️shell-chrome/🟦️.ts`, and PanelTabBar consumes `ui.tree.tabsAll`. Searching the UI tree for the adjacent `tabsEarlier` found only this type, the locale definitions and the consumer; no separate generated schema source was identified.

The existing translation-totality and PanelTabBar overflow tests were submitted together via `repo test-file`; admission did not complete during the bounded wait and the request was cancelled. No test result or typecheck pass is claimed.

The focused translation-totality and PanelTabBar tests subsequently ran via the repository light-tool route and passed all 12 cases in `20261228T051325661Z-43178-gdqcls`.

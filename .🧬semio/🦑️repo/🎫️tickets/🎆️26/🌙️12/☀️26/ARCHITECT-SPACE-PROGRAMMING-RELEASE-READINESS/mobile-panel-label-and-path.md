# Mobile panel label and Checks path

The current Toggle resolves its accessible name through useControlAccessibleLabel and the existing ui.mobilePanel.toggle locale schema. English and German both define “Panel”; the control supplies that name via its visible text or aria-label according to the active driver, and its tooltip uses the same localized owner when tooltips are enabled. No duplicate label or production override is needed. A jsdom test renders the actual Toggle in separate EN and DE shell locale instances, checks its computed name through dom-accessibility-api, and exercises Enter and Space with aria-pressed. Scoped Vitest passed 1/1.

Current source declares Architect Checks as a Details leaf, maps Details to top-right, then mobileAnchorTabsV1 concatenates default dock tabs into the mobile root strip. framework.mobile.app is an independently appended leaf containing example/mode controls, not a parent of Checks. The updated neutral dock fixture and path test assert both are separate root paths; scoped Vitest passed 1/1. The existing verify-pages.ts locator for the mobile Checks tab already matches that current-source path, so it was not changed.

The historical capture inspected separately has no visible Architect Checks leaf; it cannot prove the current source path. A newly built release must still be exercised through the existing responsive gate.

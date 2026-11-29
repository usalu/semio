# Drawing and PDF browser verification

The retained browser fixture mounts the production React shell role controls and navbar with synthetic document sessions. It uses the real control rendering, accessible labels and layout. Role actions update the fixture session. These checks cover the navbar through both transitions. They do not boot a document engine.

Both scripts passed for Drawing and PDF at 375, 768 and 1440 CSS pixels. On desktop the row contains the app name, example picker and role switch. On mobile it contains the app name and compact role switch. Adjacent edges met with zero horizontal gap, and each cell spanned the same vertical range of 0–29 pixels. The desktop Demo trigger measured 92 pixels wide. Each mobile role button measured 32 pixels wide, with a shared edge between the two.

Each navbar exposed one accessible role group. Clicking Viewer and then Editor changed the pressed state in both directions. Chrome found no duplicate passive role or mode label. The fixture and checks are second-shell-browser.tsx, second-shell-browser.mjs and role-switch-browser.mjs.

# IFC edition browser static review

The IFC2x3 snapshot declares document/header/fileName and IFC4 declares header/fileName; string values use value. Tree rows expose data-ui-node-key and aria-expanded, with a descendant disclosure button, matching the test selectors. The shell history marker reflects the focused program.

The legacy test only asserts the edition app is attached after open and reopen; attached inactive app entries do not prove focus. Assert the edition app has aria-pressed=true after each open, as the IFC4x3 workflow already does. Browser execution remains necessary to verify rendering and focus.

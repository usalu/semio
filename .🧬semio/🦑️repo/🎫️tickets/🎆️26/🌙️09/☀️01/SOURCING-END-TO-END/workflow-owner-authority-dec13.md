# Workflow Owner Authority — December 13

The root command birth dispatcher still imported and called `rootDevWorkflowFreshCapabilitiesV1`, but the live dev birth module had lost the export, causing the Workflow owner test to fail. The complete original function was found in the retained `2829ceccde19` source cut. Removing that one 886-character block from the retained file produced a byte-for-byte match with live surrounding source, establishing the exact lost block. It was restored without changing its issued native caller authority or original arguments.

The existing Workflow owner suite now passes both laws (16 assertions): plugin selection and argument preservation, and actual release-mode caller authority for the original Workflow request (run `20261213T021247457Z-9181-kjnz1m`). `repo limits` passed the restored source. No build was launched.

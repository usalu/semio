# NodeGraph operator editor browser audit

Updated the existing module map in `graph-browser.cjs` for the shared row scrolling focus dependency and React port. Chromium mounted the current operator input editor and passed at widths 156, 320, 375, 600 and 1440 across device scales 1, 1.5 and 2, with touch enabled and disabled. At 375 and 1440 the editor anchor positions were (330, 38) and (1395, 38). Assertions verified the form remained in bounds, horizontal overflow was zero, both buttons existed, a shared-border overlay path was painted, and Escape returned focus to the input.

This harness mounts the operator form only. It does not mount a complete application window and does not exercise dock folds, independent scrolling regions, or measure seam thickness. No conclusions are claimed for those requirements.

# Dismiss timing investigation

The journey’s Dismiss timer includes a one-second sleep followed by `locator.isEnabled()` and `getAttribute()` with Playwright’s default locator timeout. If the button disappears after a successful click, the enabled query can wait for a matching element before its caught failure; the combination explains a roughly 31-second report without proving the product was busy for that duration. The same race existed in both enabled checks and the attribute read.

The ticket journey now bounds these reads to 500 ms. A static regression failed before the change and passed afterwards. The actual browser journey has not yet been rerun with the corrected timing, so product Dismiss latency remains unmeasured.

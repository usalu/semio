# Trusted touch link source probe

Controlled source-host Chromium fixture `🧪️touch-link-browser.{html,tsx,mjs}` rerenders authoritative selection from interactionSelect. Red run `20261228T082523657Z-28988-ryb6ab` recorded first trusted touch pointerdown on the link with selection empty and default prevented, then a trusted compatibility click after selection became `one`, unprevented, opening a second page.

After the per-press fence, `20261228T082551030Z-31611-t2g601` passed: first author touch selected without popup and its click was prevented; second touch opened the exact locally intercepted URL. Selected additive mode toggled the selection without opening; reader touch opened the exact URL. Pointerdown events were trusted and touch-typed. This source-host fixture is not a real guest or release artifact test. No product source was edited by this probe.

Selected-link CDP touch cancellation passed in Chromium `20261228T082755048Z-43411-j9870y`: after first touch selected `one`, the second touchStart/touchCancel produced trusted touch pointerdown and pointercancel on the anchor, no popup, and retained selection. This is source-host cancellation proof, not a pinch or release guest proof.

# Sourcing Mobile Touch Journey

The managed bilingual layout journey now activates Viewer and Editor through Chromium touch at the 390 × 844 viewport. It checks the pressed role and its expected window roster after each tap, then records both rosters in the existing layout verdict. Chromium sends input through its browser protocol to each actual control’s centered hit area and disables temporary touch emulation afterward.

The focused fixture passed in real Playwright Chromium with two assertions: the visible control changed its pressed state and an independent DOM recorder observed a trusted touch pointer event on it. The full mounted locale journey and physical-device input still need verification.

# Draw mobile navbar targets

The deployed preview was measured in Chromium with touch enabled at 320 × 844 and 390 × 844 CSS pixels. Its Editor and Viewer targets measured 32 × 44 pixels, and its visible language buttons measured approximately 22.5 × 44. Chromium checked centre hit testing and document overflow independently of the React component.

The existing renderer source already sets a 2.75 rem mobile inline minimum on the role buttons. The language switch now receives the same mobile state and sets the same inline minimum on each language button. The JSDOM component tests cover both active languages, button names, pressed state and order, the mobile minimum, and absence when the preference is locked. The mobile cases failed before the sizing change. All five tests pass afterward.

A separate Chromium comparison applied the proposed minimum to all four buttons on the existing preview. The four targets each measured 44 × 44 at both fixture widths, all button centres hit the intended button, and the document width stayed equal to the viewport. This checks the proposed sizing against the current baseline layout. The strict mode of the same probe is prepared to verify the compiled candidate as served.

The neutral input and Chromium probe are [the viewport fixture](pages-navbar-targets-dec28.json) and [the target audit](pages-navbar-targets-dec28.mjs).

## Packed candidate and layout repair

Packed preview 2 measured 44 × 44 CSS pixels per button, but its shrinkable brand item became narrower than the nonshrinking role buttons it contained. The painted boxes covered adjacent controls at both 320 and 390 CSS pixels. A checked 320-pixel layout put all four targets inside the viewport with independent hit testing. Real touch input then switched from German to English, to Viewer, and back to Editor. This comparison used a temporary browser style override. The renderer fix puts the brand and controls in separate navbar items. The brand alone can shrink and clip its optional title. The compiled candidate check is pending.

## p3 compiled preview

The p3 preview compiled and packaged with release version `ac3157e485b24abdaaeee887f4987f0dedcff6db6d570eb68c4f74e2543a45dc`. At 320 px in English, all four targets are 44 × 44 and their centres hit the correct buttons, including Editor and Viewer; the Deutsch button runs from x=282.03 to x=326.03, leaving 6.03 px beyond the viewport and failing the strict bounds assertion. At 390 px all four are fully in bounds and hit. The follow-up compact-title fix is under separate verification. Pages was not changed.

Packed preview 3 verified the brand split removed hit interception. Its German language button extended 6.03 CSS pixels beyond the 320-pixel viewport, even with no document overflow. The Panel toggle occupied 64.44 pixels because its label was placed beside its icon. Reusing the shell icon label styling and setting the button itself to 44 × 44 preserved the localized accessible name. The isolated browser comparison kept all five controls in bounds, with the last edge at 305.59 CSS pixels. Button-centre hit tests and real touch interactions opened and closed Panel, switched the locale to English and opened both roles. Production styling now uses the same shared label treatment and button minimum. The compiled retest is pending.

### Scoped trace startup regression

P4 failed before mounting the editor: its shell passed the scoped root and live window IDs to an older trace cursor view-state function that treated the root as iterable. The shared trace owner now keeps cursor claims per shell, protects replacement claims from stale publish and release, and resolves its palette in the owning scope. The existing trace component suite passed 9 tests and 144,817 assertions, including independent shell and stale-claim cases; the Draw linkage check resolved 2,444 modules with no problems. A fresh ordinary preview build is running for browser verification. P4 remains unchanged.

The first refreshed preview attempt exited 137 before issuing a receipt. The repository memory guard records cancellation of PID 24696 at 891 MB, with host availability 2,796 MB, warning pressure, and 42.7 MB/s swap-out. Its role and queue have been released; the fresh native capture has priority before another preview attempt.

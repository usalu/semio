# Narrow scene settings

At 320 CSS pixels, opening the floor plan's Scene settings put Futuristic and Retro beyond the viewport and clipped Custom scale. The English packaged regression measured Retro at x=358–407 and Custom at x=288–349. [Accessibility audit](../STAFFAGE-INTERACTION-ACCESSIBILITY-AUDIT/audit.md)

The segmented group now fits the width available to its containing row. Its options wrap at their existing minimum content widths and retain radio-group keyboard behavior.

The browser probe failed against the packaged baseline and passed against the repaired prototype in Chromium and WebKit. It checked the horizontal bounds of every Style and Scale option, selected Retro and Custom with touch at 320 CSS pixels, exercised arrow-key selection and focus on desktop at 1,440 CSS pixels, and found the custom scale input in English and German.

The same eight combinations passed on the final Pages package before staging. The composed floor-plan touch workflow also applied the authored Goofy rendition and downloaded the styled composition. The complete React suite passed 668 tests across 76 files with one opt-in long catalog check skipped.

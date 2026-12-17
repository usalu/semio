# Bucket with a translated active selection

Headed normal React run `20261213T175217404Z-24347-w6ozh3` exited zero on port 6186. The test imported a patterned 32 × 32 PNG, made a 7 × 5 marquee with the keyboard, set the selected image layer’s horizontal position to +13 through Inspector, and applied Bucket. The independent Sharp RGBA oracle matched all 512 × 512 pixels after each transition. Bucket changed precisely the 35 selected source pixels at the translated coordinates. Undo and Redo matched both the filled image and the position-only change. The test checks a translation while a marquee is active.

[Headed fixture](translated-selection-bucket-browser.ts)

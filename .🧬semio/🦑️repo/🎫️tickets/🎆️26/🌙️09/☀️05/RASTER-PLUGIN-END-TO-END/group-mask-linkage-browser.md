# Mask linkage in a translated group

Headed normal React run `20261213T181901078Z-5065-g0n7bv` exited zero on port 6186. It moved a solid 32 × 32 image into a group translated 13 pixels horizontally, made a 7 × 5 marquee and selected Mask From Selection. Moving the child four pixels moved the linked mask. After unlinking, moving the child again kept the mask fixed in the translated group’s frame. Unlinking preserved its visible placement and the underlying image asset. The independent 512 × 512 RGBA oracle matched all transitions, including each Undo. The solid source isolates mask position.

[Headed fixture](group-mask-linkage-browser.ts)

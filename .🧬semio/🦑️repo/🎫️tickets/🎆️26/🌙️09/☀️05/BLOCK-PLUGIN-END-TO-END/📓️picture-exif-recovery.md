# Picture EXIF extraction recovery

The missing WebP EXIF orientation reader was exclusively created from the authenticated g1-m21 predecessor, SHA-256 `b60daaf38db299e25872019dff8a0309e33706150eb8b2601e6b72837f9306b4`. The current caller differs only by moving that helper and renaming its call. The extracted file SHA-256 is `574476fe256f0a75cea5c56d1eb9c29c27354ceae8843b69e592a0957fd044d0`; acquisition run `20270101T131208090Z-24301-8dhjb8`. Scoped caller scan found WebP orientation as its only consumer. Integration verification is delegated to the active browser suite.

The full React Shell document-load suite passed all 70 tests on current source after recovery, run `20270101T131231151Z-25817-o0q1p8`.

The dedicated Bun orientation suite passed all eight EXIF orientations against sharp with 32 assertions in 20270101T131448628Z-35321-4aanr6. The React Vitest configuration excludes that separately owned test.

Authenticated g1-m10 supplied `🫥️pending-picture/🧭️still-orientation.ts` with matching importer SHA `25cc90e3464b44510ad6c04a1fc6882adb23e9f67757faa50ac0f5a40bcf59ec`. Its companion EXIF reader extends the previously reconstructed function to accept Uint8Array; the file now exactly matches m10 SHA `ba14e2867419b0708e5de438cd1bc56563966a157cf7ac9f302beadc556c0c37`. The missing bitmap-sizing fixture was restored from the same peer with matching test owner. Vitest run `20270101T132354026Z-72852-9hb3qc` passed all 12 sizing and orientation tests.

A later replica split updated the WebP importer without its new paged EXIF reader. The aggregate reproduced the import failure in 20270101T145915301Z-78647-0g6mjx. Authenticated g1-m21 supplied both the exact matching caller f832cc7f077044bb57b63cdcdc648df3f91ce8fc271a1ccd079f203b5ad267ce and the 2,821-byte EXIF implementation 0253811f2f25058c289ec480397313bc7ba131ddfe0efd94869e2f361fb89893. The prior provider matched the documented old digest before replacement. The exact updated implementation was recovered in 20270101T150030641Z-83821-19qnot.

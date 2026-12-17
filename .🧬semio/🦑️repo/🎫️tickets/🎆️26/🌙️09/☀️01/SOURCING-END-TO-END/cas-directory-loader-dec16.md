# CAS Directory Loader

The schema for the CAS host volume specifies an ordinary directory on every platform, with no disk image or mount. The store still imported the removed `casVolumeImageV1` and checked a Darwin image mount. The constructor now uses the existing volume observation and localized refusal to reject a file or symlink, while accepting an absent or ordinary directory. No image observation is fabricated.

The exact Hub owner and corrected bundle import passed in `20261216T231243723Z-73903-ebra73`. The existing CAS volume suite first exposed the missing root refusal (4/5, `20261216T231254925Z-74022-kmy242`); after using the existing observer it passed 5/5, including its language-neutral fixture and independent Python oracle (`20261216T231306949Z-74177-zpfvb9`).

# Lane Image Ownership Contract

Installer preflight failed because the idle lane collector imported `laneOwnsImageV1`, which had disappeared from the lane owner. The authenticated sealed `60f15c7c` source defines this check as comparing the lane base's device to its parent device, returning false on a missing or unreadable path. This matches the existing lane removal code's mount-point test and preserves the collector's distinction between host-reclaimable own images and lanes inside the shared image. The exact owner function was restored; no lease, deletion or collection policy changed.

A focused test first reproduced the missing export, then passed both cases: real temporary same-device and missing paths compared with a SQLite device-identity oracle, and a dynamic import of the actual idle collector. The registered Bun direct run passed 2 tests, 3 assertions. No build, tooling promotion or live lane action was started.

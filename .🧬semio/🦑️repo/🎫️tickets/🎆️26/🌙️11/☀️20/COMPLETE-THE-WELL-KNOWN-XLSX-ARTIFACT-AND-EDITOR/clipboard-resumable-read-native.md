# Snapshot Read Reservation Native Check

The isolated `🗑️generated/ri-native` stage applies the exact live snapshot-read facade preimage and the reservation candidate, with a real-registry native test. The test covers withheld item grants, ownership on denial, original read commit, two simultaneous reservations, and paid cancellation. It is prepared but **not compiled or run**.

The managed command `repo stage cargo <ticket>/🗑️generated/ri-native --store=shared --configuration=prototype -- check -p semio-framework-value-snapshot-read --lib` produced a first-flight overlay and remained pending before compilation. Host disk was 10.03 GiB free, below its 13.5 GiB hard floor, with reclaim running. The pending command was interrupted; no native success is claimed. Resume with `test -p semio-framework-value-snapshot-read --lib native_registry_reservation_commit_and_cancel` after capacity is available. The previously executed mock fixture remains model evidence only.

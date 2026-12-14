# Hub rebooking audit

The one-slot run's IFC entity 02 waited 281 seconds for parent rebooking and then grew; entity 03 grew immediately; entity 04 subsequently waited for the 4,679 MB parent reservation again. The unit supplement is scoped to the admitted unit and released afterward. The capacity holder can lend its reservation during a wait, and an authenticated rebuild request must rebook the parent before the separate supplement is admitted. Rebooking is therefore possible between units, not necessarily every unit.

The reported raw host-available number is not the same as ledger headroom: the latter accounts for the floor, observed use and other reservations. During the second wait the log reported roughly 1.0–1.7 GiB spare above the 3,276 MB floor, with existing grants identified in the log. No supported in-place way to pin this existing grant through later waits was found under the stated constraints. No process, capacity state or cache was changed.

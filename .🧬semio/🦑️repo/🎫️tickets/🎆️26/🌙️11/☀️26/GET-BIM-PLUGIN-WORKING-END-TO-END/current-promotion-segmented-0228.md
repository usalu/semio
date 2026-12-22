# Exact-current segmented promotion

An exact-current command necessarily needs a new after-start source witness. It now requests publication admission up front, using the existing full-to-segmented reservation loop, rather than first taking a quiet grant whose planned full request could not be reduced by a later monotonic need declaration. Ordinary non-current commands retain the phased check. The existing managed grant, memory guard, exact-source check and coherent partition acceptance remain in force.

Admission now establishes the mode before the group chooses its read session. A segmented entry uses its own session and immediately clears its file, directory, listing and kind caches on release. The managed promotion fan-out is one entry at a time. The inherited-parent branch remains unchanged and still requires its existing fixed stage minimum; this change adds no inherited callers.

Neutral cases and a SQLite oracle plus the actual capacity and read-session seams were red 20261221T022649228Z-29043-0zuufw and green 20261221T022736878Z-31463-du56li. Adjacent capacity and group tests passed 24 cases/114 assertions in 20261221T022748515Z-32064-beckg0. The directory-cache release check was red 20261221T022833350Z-34679-gcvr2s and green with the group suite in 20261221T022849210Z-35630-j6ptql (11 tests/73 assertions).

The normal live installer 20261221T022820941Z-34056-k28ub3 waited for the full 2048 MB rung, was admitted on the 1024 MB segmented rung, and promoted the door, preflight, dependencies and runtime. It is an observed standalone admission, not evidence that every caller lacks an inherited grant; its remaining completion is tracked by the parent.

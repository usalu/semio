# Admission Bounds Export

Live promotion `20261217T071308138Z-89615-jimbgn` refused the unit-cache admission module because `refused-unit` imported but did not export `ADMISSION_BOUNDS_V1`. The module now re-exports the same object from the existing native compiler tempfail authority. No bounds, memory limits or admission decisions changed.

The existing refused-unit test imports the re-export and asserts object identity with the original authority. Runtime verification remains pending the active managed dependency recovery; no competing promotion was started.

# 3D subset-sum objective transition

Selecting subset sum now initializes an absent target in the same guarded rules edit. It uses the first available finite positive primitive container's nominal volume, then the first available box part's nominal volume, then 1 mm³ if neither is computable. Existing explicit targets are retained. The value is visible in the existing target-volume inspector field and may be edited.

The paired objective and target change has one schema-defined edit with both old values guarded, an inverse, and atomic rules validation. Fixture vectors cover box, cylinder, zero quantity, existing target, part fallback and empty input. SQLite independently checked those six values and the three authored schema variants. Rust regression tests exercise the paired edit and resident-run command dispatch; they were not compiled or run in this session. No browser verification was performed.

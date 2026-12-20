# Hub Schema Cache Root Isolation

The schema resolver cached the first checkout catalog, module IDs and Ajv documents globally. A neutral two-root fixture with identical schema IDs but different catalog paths and referenced value types reproduced stale validation: the second root rejected its own valid integer after the first loaded a string schema.

The harness now keys its catalog, strict Ajv instance, module IDs and registered IDs by canonical real path. Dependency and reference registration remains scoped within the selected root, including recursive references. The focused Bun fixture compares each root against independent Ajv validation and revisits the first after the second. It failed before the repair and passed afterward with ten assertions. No staged source cut was modified.

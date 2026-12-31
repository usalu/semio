# WGPU keyboard and touch hook ownership

Keyboard and touch shell hooks now retain the input session plugin and instance for Select and Verb outcomes and submit through the owner-aware dispatcher. Existing hook argument payloads, including explicit window IDs, remain unchanged. The app-wide interaction selection does not invent a window argument.

A temporary source-level check covered all four branches and was red before the change and green afterward. It cannot verify native dispatch behavior and was removed because it duplicates implementation details. Native compile and integration testing require the separately coordinated WGPU build.

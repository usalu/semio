# PLY prefix element compatibility

The mounted point decoder now walks scalar and list properties in elements declared before `vertex`, preserving ASCII and both binary byte orders. Lists use integer count types, check remaining input before advancing, and never allocate topology. Existing source, header, token and vertex limits remain unchanged. Vertex properties are still restricted to scalar fields; topology after vertices remains discarded.

Neutral prefix vectors cover all three encodings and compare exact positions with Three.js PLYLoader. Malformed, negative, excessive and truncated prefix inputs are refused. The existing worker suite passed 9 tests (44 assertions), and the decoder passed a standalone TypeScript no-emit check. No browser or native job was run.

# PLY vertex list attributes

The mounted point decoder now accepts list-valued vertex properties and discards their items without allocating a list. The cursor shared with prefix elements checks integer count types, rejects negative, oversized or truncated list payloads, and validates bounded ASCII items. The scalar-only binary vertex path retains its fixed-stride reads. Position fields and complete RGB channels must remain scalar. Existing source, vertex, header and ASCII scalar-token caps are unchanged.

Neutral fixtures with lists before and between position fields passed against Three.js PLYLoader for ASCII and both binary byte orders, including exact positions and linear colors. Additional cases cover prefix plus vertex lists, empty lists, invalid/negative/excessive counts, oversized ASCII tokens, truncated binary bodies and nonscalar rendering fields. The worker suite passed 12 tests and 74 assertions; standalone TypeScript no-emit passed. No native or browser job was run.

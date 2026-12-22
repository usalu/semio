# Scene resource discovery readiness

The scene-resource gate now resolves a lane name through only its declared World3d or Canvas2d enum and returns that enum’s canonical body key. Unknown names, foreign-family names and non-scene surface families are refused.

When the gate has scanned the candidate to its end and established that no scene resource, manifest or verified lane is retained, inline completion resets stale driver frontiers and records the exact current document generation and revision. Publication still requires the `Done` phase and equality with both identities; later discard clears readiness. The current caller invokes inline completion only from the resource gate’s `End` transition.

The neutral `🔣️inline-discovery.json` fixture covers six lane mappings/refusals and three generation/revision cases. SQLite independently checked those nine laws against the canonical lane tables. A Rust fixture consumer was added but has not been compiled. No heavyweight build was launched.

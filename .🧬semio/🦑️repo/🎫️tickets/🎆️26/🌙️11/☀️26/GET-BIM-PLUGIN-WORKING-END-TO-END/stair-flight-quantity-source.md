# Stair-flight quantity source

IfcOpenShell independently read both historical captures. The first three stair-flight quantity sets contain Length and Width only:

- #2062, relation #4845: 2.64 and 0.9.
- #2076, relation #4849: 1.82 and 0.9.
- #2082, relation #4853: 1.56 and 0.9.

The warm IFC emitter reads each inferred `flight.length` and the enclosing `run.width`. The private source donor captures these fields from the completed straight or half-turn run proof. The half-turn proof does not retain width itself; the source owner reads the indexed authored stair width under the same snapshot scope, matching the run calculation. Capture binds the exact stair ordinal and flight index, snapshot lease, revision, operation, generation and parent.

The source is limited to the supported straight and half-turn owners; the issued IFC product must be authenticated separately by the writer. Existing run preparation inherits storey-key lookups. The donor and local adapter passed rustfmt parsing but were not compiled or replayed.

The warm quantity relation identity falls back to `#<product entity>` because flight products do not register in the element identity map. The flight product tag uses the authored stair key followed by `:flight` and its decimal index, but that tag is not the quantity relation key. A private writer seam authenticates the parent stair and flight graph receipts and returns only the issued product ID.

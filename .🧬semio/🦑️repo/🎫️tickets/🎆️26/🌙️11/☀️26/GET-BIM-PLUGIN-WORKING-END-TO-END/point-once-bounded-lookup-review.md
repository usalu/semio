# Point Once Bounded Lookup Review

Read-only review of zii sources; no build. IFC writer existing_point_step charges (shared.len + issued_points.len + 2) times 4096 work atomically before doing any lookup. Any turn with less available fuel makes no lookup progress; a denied or backing-reservation retry starts again. The exact mounted host cap and actual starvation in a mounted original carrier were not established.

The original bootstrap and inventory require the shared map empty. A narrow original-only cursor can assert that invariant, then retain an index into issued_points and compare each actual row in insertion order with a bounded byte cursor, binding the source, writer and index extent and revalidating before append. Keep the existing warm lookup for the separate staged path until it has its own genuinely bounded ordered-map seam; Rust BTreeMap does not expose a paid node cursor, so do not scan or copy it in one turn.

The seam owns append_point_once_inner and receive_point_once_step in the IFC writer, including reservation and retirement of cursor state. Callers include the horizontal wall point and slab/shape receivers, the writer wall-axis receiver, and the direct StagedExport probe. Preserve shared-first warm reuse and issued point insertion order.

# Sourcing preview bounds cache audit

`🧬️schema/🧾️domain/🧊️rich.rs::preview_kind_bounds` computes model and pending-envelope bounds from all eight corners, applying the declared representation placement. For resolved geometry it transforms every instance vertex, and its cache key includes the geometry identity, instance count, offset, quaternion, and scale. The contributing `🧊️scene/🦀️.rs::SceneInstance` contains only a mesh index and translation, so the vertex calculation is consistent with that instance shape.

This narrow check did not establish a defect or justify a source change. It does not prove all geometry lifecycle paths correct. Native execution was not run.

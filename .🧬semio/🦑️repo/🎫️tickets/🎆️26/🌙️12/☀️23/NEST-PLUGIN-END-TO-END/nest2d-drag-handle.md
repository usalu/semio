# 2D drag handle geometry

The canvas computed the rotation handle from selected shapes before applying the local held drag offset, while the shapes and their corner handles were drawn after the offset. In the transient drag rendering path the rotation stem and knob therefore remained at the old location. Shapes are now translated before their common handle is calculated and painted, preserving existing peer-held and rotation behavior.

A neutral fixture and Rust scene test compare the rendered stem before and during a drag. An independent JavaScript bounds calculation confirmed the fixture's expected displacement. Native scene tests, retained gesture overlay, mounted pointer interaction and live solver rendering were not run.

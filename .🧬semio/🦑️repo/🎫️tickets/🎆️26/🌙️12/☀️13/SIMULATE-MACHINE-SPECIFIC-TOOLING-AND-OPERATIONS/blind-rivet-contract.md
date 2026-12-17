# Blind Rivet Durable Contract

The operation references its selected upper member through step.input and its lower member through lower_input. The two references denote piece revisions. The pose locates the tool on the upper surface.

The recipe binds thirteen length parameters and the operation stores their binary64 values: shank_radius, body_length, min_grip, max_grip, min_radial_clearance, max_radial_clearance, head_radius, head_height, upset_radius, upset_height, nose_radius, nose_length, and mandrel_radius. The mandrel radius retains the installed sleeve lumen. The bore, approach clearance, installed geometry and physical joint are derived from certified live members and are not serialized as authored parameters.

Reserve SQLite measure and recipe tables 62 and 63, protobuf measure tag 17, and recipe tag 21. Geometry, editor, schemas and coordinated replay remain owned by the root workstream.

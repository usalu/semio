CREATE TABLE puzzle3_document (id INTEGER PRIMARY KEY, schema TEXT NOT NULL, domain TEXT NOT NULL);
CREATE TABLE puzzle3_meta (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES puzzle3_document(id));
CREATE TABLE puzzle3_catalog (id INTEGER PRIMARY KEY, meta_id INTEGER NOT NULL REFERENCES puzzle3_meta(id));
CREATE TABLE puzzle3_object_kind (id INTEGER PRIMARY KEY, catalog_id INTEGER NOT NULL REFERENCES puzzle3_catalog(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, label TEXT NOT NULL, description TEXT NOT NULL, icon TEXT NOT NULL, image TEXT NOT NULL, unit TEXT NOT NULL, abstract INTEGER NOT NULL, variant TEXT);
CREATE TABLE puzzle3_object_kind_base (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_object_kind(id), ordinal INTEGER NOT NULL, value TEXT NOT NULL);
CREATE TABLE puzzle3_representation (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_object_kind(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, url TEXT NOT NULL, mime TEXT NOT NULL, lod TEXT, description TEXT NOT NULL);
CREATE TABLE puzzle3_representation_tag (id INTEGER PRIMARY KEY, representation_id INTEGER NOT NULL REFERENCES puzzle3_representation(id), ordinal INTEGER NOT NULL, value TEXT NOT NULL);
CREATE TABLE puzzle3_vortex_template (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_object_kind(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, label TEXT NOT NULL, description TEXT NOT NULL, icon TEXT NOT NULL, vortex_kind TEXT,
 point_x REAL, point_x_ieee754_bits INTEGER NOT NULL, point_x_numeric_class TEXT NOT NULL,
 point_y REAL, point_y_ieee754_bits INTEGER NOT NULL, point_y_numeric_class TEXT NOT NULL,
 point_z REAL, point_z_ieee754_bits INTEGER NOT NULL, point_z_numeric_class TEXT NOT NULL,
 direction_x REAL, direction_x_ieee754_bits INTEGER NOT NULL, direction_x_numeric_class TEXT NOT NULL,
 direction_y REAL, direction_y_ieee754_bits INTEGER NOT NULL, direction_y_numeric_class TEXT NOT NULL,
 direction_z REAL, direction_z_ieee754_bits INTEGER NOT NULL, direction_z_numeric_class TEXT NOT NULL,
 t REAL, t_ieee754_bits INTEGER, t_numeric_class TEXT, mandatory INTEGER,
 radius REAL, radius_ieee754_bits INTEGER, radius_numeric_class TEXT);
CREATE TABLE puzzle3_attribute (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_object_kind(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, definition TEXT);
CREATE TABLE puzzle3_author (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_object_kind(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, name TEXT NOT NULL, email TEXT NOT NULL, role TEXT, rank INTEGER);
CREATE TABLE puzzle3_vortex_kind (id INTEGER PRIMARY KEY, catalog_id INTEGER NOT NULL REFERENCES puzzle3_catalog(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, code TEXT, label TEXT, position INTEGER, description TEXT NOT NULL, icon TEXT NOT NULL, color TEXT NOT NULL, default_cable_kind TEXT NOT NULL, name TEXT);
CREATE TABLE puzzle3_vortex_kind_compatible (id INTEGER PRIMARY KEY, kind_id INTEGER NOT NULL REFERENCES puzzle3_vortex_kind(id), ordinal INTEGER NOT NULL, value TEXT NOT NULL);
CREATE TABLE puzzle3_cable_kind (id INTEGER PRIMARY KEY, catalog_id INTEGER NOT NULL REFERENCES puzzle3_catalog(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, label TEXT NOT NULL, name TEXT NOT NULL, default_attraction_kind TEXT NOT NULL);
CREATE TABLE puzzle3_attraction_kind (id INTEGER PRIMARY KEY, catalog_id INTEGER NOT NULL REFERENCES puzzle3_catalog(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, label TEXT NOT NULL, name TEXT NOT NULL);
CREATE TABLE puzzle3_compatibility (id INTEGER PRIMARY KEY, meta_id INTEGER NOT NULL REFERENCES puzzle3_meta(id), ordinal INTEGER NOT NULL, source TEXT NOT NULL, target TEXT NOT NULL, bidirectional INTEGER NOT NULL, important INTEGER NOT NULL, specificity TEXT NOT NULL, native_id TEXT);
CREATE TABLE puzzle3_object (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES puzzle3_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, label TEXT, object_kind TEXT, anchor TEXT NOT NULL,
 origin_x REAL, origin_x_ieee754_bits INTEGER NOT NULL, origin_x_numeric_class TEXT NOT NULL,
 origin_y REAL, origin_y_ieee754_bits INTEGER NOT NULL, origin_y_numeric_class TEXT NOT NULL,
 origin_z REAL, origin_z_ieee754_bits INTEGER NOT NULL, origin_z_numeric_class TEXT NOT NULL,
 orientation_x REAL, orientation_x_ieee754_bits INTEGER, orientation_x_numeric_class TEXT,
 orientation_y REAL, orientation_y_ieee754_bits INTEGER, orientation_y_numeric_class TEXT,
 orientation_z REAL, orientation_z_ieee754_bits INTEGER, orientation_z_numeric_class TEXT,
 orientation_w REAL, orientation_w_ieee754_bits INTEGER, orientation_w_numeric_class TEXT,
 mesh_url TEXT, representation_id TEXT, hidden INTEGER NOT NULL, locked INTEGER NOT NULL);
CREATE TABLE puzzle3_object_scale (id INTEGER PRIMARY KEY, object_id INTEGER NOT NULL REFERENCES puzzle3_object(id), kind TEXT NOT NULL,
 uniform_value REAL, uniform_value_ieee754_bits INTEGER, uniform_value_numeric_class TEXT,
 x REAL, x_ieee754_bits INTEGER, x_numeric_class TEXT,
 y REAL, y_ieee754_bits INTEGER, y_numeric_class TEXT,
 z REAL, z_ieee754_bits INTEGER, z_numeric_class TEXT);
CREATE TABLE puzzle3_vortex (id INTEGER PRIMARY KEY, object_id INTEGER NOT NULL REFERENCES puzzle3_object(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, vortex_kind TEXT, label TEXT,
 position_x REAL, position_x_ieee754_bits INTEGER NOT NULL, position_x_numeric_class TEXT NOT NULL,
 position_y REAL, position_y_ieee754_bits INTEGER NOT NULL, position_y_numeric_class TEXT NOT NULL,
 position_z REAL, position_z_ieee754_bits INTEGER NOT NULL, position_z_numeric_class TEXT NOT NULL,
 direction_x REAL, direction_x_ieee754_bits INTEGER, direction_x_numeric_class TEXT,
 direction_y REAL, direction_y_ieee754_bits INTEGER, direction_y_numeric_class TEXT,
 direction_z REAL, direction_z_ieee754_bits INTEGER, direction_z_numeric_class TEXT,
 radius REAL, radius_ieee754_bits INTEGER, radius_numeric_class TEXT, hidden INTEGER NOT NULL, locked INTEGER NOT NULL);
CREATE TABLE puzzle3_attraction (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES puzzle3_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, attracting TEXT NOT NULL, attracted TEXT NOT NULL,
 gap REAL, gap_ieee754_bits INTEGER NOT NULL, gap_numeric_class TEXT NOT NULL,
 shift REAL, shift_ieee754_bits INTEGER NOT NULL, shift_numeric_class TEXT NOT NULL,
 rise REAL, rise_ieee754_bits INTEGER NOT NULL, rise_numeric_class TEXT NOT NULL,
 rotation REAL, rotation_ieee754_bits INTEGER NOT NULL, rotation_numeric_class TEXT NOT NULL,
 turn REAL, turn_ieee754_bits INTEGER NOT NULL, turn_numeric_class TEXT NOT NULL,
 tilt REAL, tilt_ieee754_bits INTEGER NOT NULL, tilt_numeric_class TEXT NOT NULL,
 x REAL, x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL,
 y REAL, y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL);
CREATE TABLE puzzle3_target (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES puzzle3_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL,
 origin_x REAL, origin_x_ieee754_bits INTEGER NOT NULL, origin_x_numeric_class TEXT NOT NULL,
 origin_y REAL, origin_y_ieee754_bits INTEGER NOT NULL, origin_y_numeric_class TEXT NOT NULL,
 origin_z REAL, origin_z_ieee754_bits INTEGER NOT NULL, origin_z_numeric_class TEXT NOT NULL,
 orientation_x REAL, orientation_x_ieee754_bits INTEGER, orientation_x_numeric_class TEXT,
 orientation_y REAL, orientation_y_ieee754_bits INTEGER, orientation_y_numeric_class TEXT,
 orientation_z REAL, orientation_z_ieee754_bits INTEGER, orientation_z_numeric_class TEXT,
 orientation_w REAL, orientation_w_ieee754_bits INTEGER, orientation_w_numeric_class TEXT,
 hidden INTEGER NOT NULL, locked INTEGER NOT NULL);
CREATE TABLE puzzle3_target_scale (id INTEGER PRIMARY KEY, target_id INTEGER NOT NULL REFERENCES puzzle3_target(id), kind TEXT NOT NULL,
 uniform_value REAL, uniform_value_ieee754_bits INTEGER, uniform_value_numeric_class TEXT,
 x REAL, x_ieee754_bits INTEGER, x_numeric_class TEXT,
 y REAL, y_ieee754_bits INTEGER, y_numeric_class TEXT,
 z REAL, z_ieee754_bits INTEGER, z_numeric_class TEXT);
CREATE TABLE puzzle3_reference (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES puzzle3_document(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL,
 origin_x REAL, origin_x_ieee754_bits INTEGER NOT NULL, origin_x_numeric_class TEXT NOT NULL,
 origin_y REAL, origin_y_ieee754_bits INTEGER NOT NULL, origin_y_numeric_class TEXT NOT NULL,
 origin_z REAL, origin_z_ieee754_bits INTEGER NOT NULL, origin_z_numeric_class TEXT NOT NULL,
 width_world REAL, width_world_ieee754_bits INTEGER NOT NULL, width_world_numeric_class TEXT NOT NULL,
 locked INTEGER NOT NULL, hidden INTEGER NOT NULL);
CREATE TABLE puzzle3_reference_source (id INTEGER PRIMARY KEY, reference_id INTEGER NOT NULL REFERENCES puzzle3_reference(id), url TEXT NOT NULL, media_kind TEXT);

CREATE TABLE puzzle3_representation_attribute (id INTEGER PRIMARY KEY, representation_id INTEGER NOT NULL REFERENCES puzzle3_representation(id), ordinal INTEGER NOT NULL, native_id TEXT NOT NULL, key TEXT NOT NULL, value TEXT NOT NULL, definition TEXT);

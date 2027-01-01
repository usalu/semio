CREATE TABLE nest2d_document (
 id INTEGER PRIMARY KEY CHECK(id=1),
 schema_id TEXT NOT NULL
);
CREATE TABLE nest2d_rules (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES nest2d_document(id),
 spacing REAL,
 kerf REAL,
 objective TEXT NOT NULL,
 part_in_hole INTEGER NOT NULL CHECK(part_in_hole IN (0,1)),
 common_line INTEGER NOT NULL CHECK(common_line IN (0,1)),
 guillotine INTEGER NOT NULL CHECK(guillotine IN (0,1)),
 start_corner TEXT NOT NULL,
 work_limit TEXT,
 seed TEXT NOT NULL,
 search_lanes INTEGER CHECK(search_lanes BETWEEN 1 AND 16),
 curve_tolerance REAL,
 linear_gap REAL,
 linear_priority TEXT CHECK(linear_priority IN ('Input','LongestFirst','ShortestFirst')),
 spacing_ieee754_bits INTEGER NOT NULL, spacing_numeric_class TEXT NOT NULL, kerf_ieee754_bits INTEGER NOT NULL, kerf_numeric_class TEXT NOT NULL,
 curve_tolerance_ieee754_bits INTEGER, curve_tolerance_numeric_class TEXT,
 linear_gap_ieee754_bits INTEGER, linear_gap_numeric_class TEXT
);
CREATE TABLE nest2d_linear_vertex (
 id INTEGER PRIMARY KEY,
 rules_id INTEGER NOT NULL REFERENCES nest2d_rules(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 x REAL,
 y REAL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL, y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL
);
CREATE TABLE nest2d_linear_element (
 id INTEGER PRIMARY KEY,
 rules_id INTEGER NOT NULL REFERENCES nest2d_rules(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 part_id TEXT NOT NULL,
 copy_index INTEGER NOT NULL CHECK(copy_index>=0),
 start_x REAL,
 start_y REAL,
 end_x REAL,
 end_y REAL,
 pinned_distance REAL,
 start_x_ieee754_bits INTEGER NOT NULL, start_x_numeric_class TEXT NOT NULL, start_y_ieee754_bits INTEGER NOT NULL, start_y_numeric_class TEXT NOT NULL,
 end_x_ieee754_bits INTEGER NOT NULL, end_x_numeric_class TEXT NOT NULL, end_y_ieee754_bits INTEGER NOT NULL, end_y_numeric_class TEXT NOT NULL,
 pinned_distance_ieee754_bits INTEGER, pinned_distance_numeric_class TEXT
);
CREATE TABLE nest2d_part (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES nest2d_document(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 authored_id TEXT NOT NULL,
 label TEXT,
 quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 4294967295),
 priority INTEGER NOT NULL,
 value REAL,
 orientation TEXT NOT NULL CHECK(orientation IN ('Fixed','Step','List','Free')),
 step_degrees REAL,
 mirrorable INTEGER NOT NULL CHECK(mirrorable IN (0,1)),
 grain_degrees REAL,
 material TEXT,
 thickness REAL,
 spacing REAL,
 group_name TEXT,
 minimum_grade INTEGER,
 value_ieee754_bits INTEGER NOT NULL, value_numeric_class TEXT NOT NULL, step_degrees_ieee754_bits INTEGER, step_degrees_numeric_class TEXT, grain_degrees_ieee754_bits INTEGER, grain_degrees_numeric_class TEXT, thickness_ieee754_bits INTEGER, thickness_numeric_class TEXT, spacing_ieee754_bits INTEGER, spacing_numeric_class TEXT
);
CREATE TABLE nest2d_part_angle (
 id INTEGER PRIMARY KEY,
 part_id INTEGER NOT NULL REFERENCES nest2d_part(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 degrees REAL,
 degrees_ieee754_bits INTEGER NOT NULL, degrees_numeric_class TEXT NOT NULL
);
CREATE TABLE nest2d_part_stock (
 id INTEGER PRIMARY KEY,
 part_id INTEGER NOT NULL REFERENCES nest2d_part(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 stock_id TEXT NOT NULL
);
CREATE TABLE nest2d_stock (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES nest2d_document(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 authored_id TEXT NOT NULL,
 label TEXT,
 outline TEXT NOT NULL CHECK(outline IN ('Rectangle','Contour')),
 width REAL,
 height REAL,
 quantity INTEGER NOT NULL CHECK(quantity BETWEEN 1 AND 4294967295),
 cost REAL,
 material TEXT,
 thickness REAL,
 grain_degrees REAL,
 remnant INTEGER NOT NULL CHECK(remnant IN (0,1)),
 margin_left REAL,
 margin_right REAL,
 margin_top REAL,
 margin_bottom REAL,
 width_ieee754_bits INTEGER, width_numeric_class TEXT, height_ieee754_bits INTEGER, height_numeric_class TEXT, cost_ieee754_bits INTEGER NOT NULL, cost_numeric_class TEXT NOT NULL, thickness_ieee754_bits INTEGER, thickness_numeric_class TEXT, grain_degrees_ieee754_bits INTEGER, grain_degrees_numeric_class TEXT, margin_left_ieee754_bits INTEGER NOT NULL, margin_left_numeric_class TEXT NOT NULL, margin_right_ieee754_bits INTEGER NOT NULL, margin_right_numeric_class TEXT NOT NULL, margin_top_ieee754_bits INTEGER NOT NULL, margin_top_numeric_class TEXT NOT NULL, margin_bottom_ieee754_bits INTEGER NOT NULL, margin_bottom_numeric_class TEXT NOT NULL
);
CREATE TABLE nest2d_zone (
 id INTEGER PRIMARY KEY,
 stock_id INTEGER NOT NULL REFERENCES nest2d_stock(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 authored_id TEXT NOT NULL,
 kind TEXT NOT NULL CHECK(kind IN ('Defect','Quality')),
 grade INTEGER
);
CREATE TABLE nest2d_contour (
 id INTEGER PRIMARY KEY,
 owner TEXT NOT NULL CHECK(owner IN ('part-outline','part-hole','stock-outline','stock-hole','zone')),
 owner_id INTEGER NOT NULL,
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 start_x REAL,
 start_y REAL,
 start_x_ieee754_bits INTEGER NOT NULL, start_x_numeric_class TEXT NOT NULL, start_y_ieee754_bits INTEGER NOT NULL, start_y_numeric_class TEXT NOT NULL
);
CREATE TABLE nest2d_segment (
 id INTEGER PRIMARY KEY,
 contour_id INTEGER NOT NULL REFERENCES nest2d_contour(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 kind TEXT NOT NULL CHECK(kind IN ('Line','Arc','Cubic')),
 to_x REAL,
 to_y REAL,
 control1_x REAL,
 control1_y REAL,
 control2_x REAL,
 control2_y REAL,
 bulge REAL,
 to_x_ieee754_bits INTEGER NOT NULL, to_x_numeric_class TEXT NOT NULL, to_y_ieee754_bits INTEGER NOT NULL, to_y_numeric_class TEXT NOT NULL, control1_x_ieee754_bits INTEGER, control1_x_numeric_class TEXT, control1_y_ieee754_bits INTEGER, control1_y_numeric_class TEXT, control2_x_ieee754_bits INTEGER, control2_x_numeric_class TEXT, control2_y_ieee754_bits INTEGER, control2_y_numeric_class TEXT, bulge_ieee754_bits INTEGER, bulge_numeric_class TEXT
);
CREATE TABLE nest2d_placement (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES nest2d_document(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 part_id TEXT NOT NULL,
 copy_index INTEGER NOT NULL,
 stock_id TEXT NOT NULL,
 stock_copy INTEGER NOT NULL,
 x REAL,
 y REAL,
 angle REAL,
 mirrored INTEGER NOT NULL CHECK(mirrored IN (0,1)),
 pinned INTEGER NOT NULL CHECK(pinned IN (0,1)),
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL, y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL, angle_ieee754_bits INTEGER NOT NULL, angle_numeric_class TEXT NOT NULL
);

CREATE TABLE nest2d_waiting_reservation (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES nest2d_document(id),
 ordinal INTEGER NOT NULL CHECK(ordinal>=0),
 part_id TEXT NOT NULL,
 copy_index INTEGER NOT NULL CHECK(copy_index>=0)
);

CREATE TABLE nest2d_linear_result (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES nest2d_document(id), kind TEXT NOT NULL CHECK(kind IN ('sealed','stage')),
 source TEXT NOT NULL, run_id TEXT NOT NULL, placement_total INTEGER, unplaced_total INTEGER,
 CHECK((kind='sealed' AND placement_total IS NULL AND unplaced_total IS NULL) OR (kind='stage' AND placement_total BETWEEN 0 AND 4294967295 AND unplaced_total BETWEEN 0 AND 4294967295))
);
CREATE TABLE nest2d_linear_result_placement (
 id INTEGER PRIMARY KEY, result_id INTEGER NOT NULL REFERENCES nest2d_linear_result(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), part_id TEXT NOT NULL, copy_index INTEGER NOT NULL CHECK(copy_index>=0),
 distance REAL, x REAL, y REAL, angle REAL,
 distance_ieee754_bits INTEGER NOT NULL, distance_numeric_class TEXT NOT NULL, x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL, y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL, angle_ieee754_bits INTEGER NOT NULL, angle_numeric_class TEXT NOT NULL
);
CREATE TABLE nest2d_linear_result_unplaced (
 id INTEGER PRIMARY KEY, result_id INTEGER NOT NULL REFERENCES nest2d_linear_result(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), part_id TEXT NOT NULL, copy_index INTEGER NOT NULL CHECK(copy_index>=0)
);

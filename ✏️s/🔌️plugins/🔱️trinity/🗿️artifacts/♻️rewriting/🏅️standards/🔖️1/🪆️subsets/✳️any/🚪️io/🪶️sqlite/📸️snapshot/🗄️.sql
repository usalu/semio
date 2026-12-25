CREATE TABLE rewriting_document (id INTEGER PRIMARY KEY, working_graph_id INTEGER NOT NULL REFERENCES jack_document(id));
CREATE TABLE rewriting_layout (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES rewriting_document(id),
 map_key TEXT NOT NULL,
 x REAL,
 y REAL,
 x_ieee754_bits INTEGER NOT NULL,
 x_numeric_class TEXT NOT NULL,
 y_ieee754_bits INTEGER NOT NULL,
 y_numeric_class TEXT NOT NULL
);
CREATE TABLE rewriting_value (
 id INTEGER PRIMARY KEY,
 variant TEXT NOT NULL
);
CREATE TABLE rewriting_binding (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES rewriting_document(id),
 map_key TEXT NOT NULL,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id)
);
CREATE TABLE rewriting_boolean (
 id INTEGER PRIMARY KEY,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id),
 value INTEGER NOT NULL
);
CREATE TABLE rewriting_number (
 id INTEGER PRIMARY KEY,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id),
 value REAL,
 value_ieee754_bits INTEGER NOT NULL,
 value_numeric_class TEXT NOT NULL
);
CREATE TABLE rewriting_string (
 id INTEGER PRIMARY KEY,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id),
 value TEXT NOT NULL
);
CREATE TABLE rewriting_array_element (
 id INTEGER PRIMARY KEY,
 array_id INTEGER NOT NULL REFERENCES rewriting_value(id),
 ordinal INTEGER NOT NULL,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id)
);
CREATE TABLE rewriting_object_member (
 id INTEGER PRIMARY KEY,
 object_id INTEGER NOT NULL REFERENCES rewriting_value(id),
 ordinal INTEGER NOT NULL,
 map_key TEXT NOT NULL,
 value_id INTEGER NOT NULL REFERENCES rewriting_value(id)
);
CREATE TABLE rewriting_rule (id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES rewriting_document(id), condition TEXT, mode TEXT NOT NULL CHECK (mode IN ('once','all','exhaustive')), dangling TEXT NOT NULL CHECK (dangling IN ('delete','refuse')), injective INTEGER NOT NULL CHECK (injective IN (0,1)), steps INTEGER NOT NULL, elements INTEGER NOT NULL, matches INTEGER NOT NULL, times INTEGER);
CREATE TABLE rewriting_node (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL REFERENCES rewriting_rule(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), var TEXT NOT NULL, kind TEXT, role TEXT NOT NULL CHECK (role IN ('preserve','delete','create','forbid')), forbidden_group TEXT, ensure INTEGER NOT NULL CHECK (ensure IN (0,1)), new_kind TEXT);
CREATE TABLE rewriting_port (id INTEGER PRIMARY KEY, node_id INTEGER NOT NULL REFERENCES rewriting_node(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), port TEXT NOT NULL, kind TEXT, direction TEXT CHECK (direction IN ('in','out','undirected')), new_kind TEXT, role TEXT CHECK (role IN ('delete','create')), any_port INTEGER CHECK (any_port IN (0,1)), free INTEGER CHECK (free IN (0,1)));
CREATE TABLE rewriting_edge (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL REFERENCES rewriting_rule(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), var TEXT NOT NULL, kind TEXT, role TEXT NOT NULL CHECK (role IN ('preserve','delete','create','forbid')), forbidden_group TEXT, ensure INTEGER NOT NULL CHECK (ensure IN (0,1)), directed INTEGER NOT NULL CHECK (directed IN (0,1)), source_node TEXT NOT NULL, source_port TEXT, target_node TEXT NOT NULL, target_port TEXT, new_kind TEXT);
CREATE TABLE rewriting_assignment (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL REFERENCES rewriting_rule(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), var TEXT NOT NULL, property TEXT NOT NULL, expression TEXT NOT NULL);
CREATE TABLE rewriting_parameter (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL REFERENCES rewriting_rule(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), name TEXT NOT NULL, kind TEXT NOT NULL CHECK (kind IN ('string','number','boolean')), value_id INTEGER NOT NULL REFERENCES rewriting_value(id));
CREATE TABLE rewriting_group (id INTEGER PRIMARY KEY, rule_id INTEGER NOT NULL REFERENCES rewriting_rule(id), ordinal INTEGER NOT NULL CHECK (ordinal >= 0), name TEXT NOT NULL, condition TEXT);
CREATE TABLE jack_document (
 id INTEGER PRIMARY KEY,
 schema TEXT NOT NULL,
 name TEXT NOT NULL,
 manifest_id TEXT NOT NULL,
 root_node_id TEXT,
 query TEXT NOT NULL
);
CREATE TABLE jack_camera (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES jack_document(id),
 x REAL,
 y REAL,
 zoom REAL,
 x_ieee754_bits INTEGER NOT NULL,
 x_numeric_class TEXT NOT NULL,
 y_ieee754_bits INTEGER NOT NULL,
 y_numeric_class TEXT NOT NULL,
 zoom_ieee754_bits INTEGER NOT NULL,
 zoom_numeric_class TEXT NOT NULL
);
CREATE TABLE jack_content_child (
 id INTEGER PRIMARY KEY,
 document_id INTEGER NOT NULL REFERENCES jack_document(id),
 child_id TEXT NOT NULL,
 artifact_id TEXT NOT NULL,
 artifact_kind TEXT NOT NULL,
 standard TEXT NOT NULL,
 subset TEXT NOT NULL
);

CREATE TABLE fem3d_document (id INTEGER PRIMARY KEY);
CREATE TABLE fem3d_solid (
 id INTEGER PRIMARY KEY, document_id INTEGER NOT NULL REFERENCES fem3d_document(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), authored_id TEXT NOT NULL, name TEXT NOT NULL,
 base_z REAL, height REAL, layers TEXT NOT NULL, mesh_size REAL, material_id TEXT NOT NULL, axis TEXT NOT NULL CHECK(axis IN ('x','y','z')),
 base_z_ieee754_bits INTEGER NOT NULL, base_z_numeric_class TEXT NOT NULL CHECK(base_z_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 height_ieee754_bits INTEGER NOT NULL, height_numeric_class TEXT NOT NULL CHECK(height_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 mesh_size_ieee754_bits INTEGER, mesh_size_numeric_class TEXT CHECK(mesh_size_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem3d_outline_vertex (
 id INTEGER PRIMARY KEY, solid_id INTEGER NOT NULL REFERENCES fem3d_solid(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL, authored_id TEXT NOT NULL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);
CREATE TABLE fem3d_hole (id INTEGER PRIMARY KEY, solid_id INTEGER NOT NULL REFERENCES fem3d_solid(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0));
CREATE TABLE fem3d_hole_vertex (
 id INTEGER PRIMARY KEY, hole_id INTEGER NOT NULL REFERENCES fem3d_hole(id), ordinal INTEGER NOT NULL CHECK(ordinal>=0), x REAL, y REAL, authored_id TEXT NOT NULL,
 x_ieee754_bits INTEGER NOT NULL, x_numeric_class TEXT NOT NULL CHECK(x_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan')),
 y_ieee754_bits INTEGER NOT NULL, y_numeric_class TEXT NOT NULL CHECK(y_numeric_class IN ('finite','positiveInfinity','negativeInfinity','nan'))
);

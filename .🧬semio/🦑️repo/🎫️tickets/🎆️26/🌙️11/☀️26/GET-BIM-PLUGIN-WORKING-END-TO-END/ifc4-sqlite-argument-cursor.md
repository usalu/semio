# IFC4 SQLite Argument Cursor

Private delta 8659dfea97e1bf925a2fcbe1cbe57f1b6aa820e6bda72e5712cfd86aa43c8dea follows the entity ID and class frames. It binds the claimed entity row to the existing validated argument relation index and discovers ordinal positions through paid binary-search turns. A claimed row remains available until acknowledged, with duplicate claims and ordinal gaps refused. The existing catalog remains a prerequisite.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-arguments.py passed for the first IfcWall argument and ordering of out-of-order SQL rows. The independent Rust fixture covers retry and invalid relationship cases but was syntax-checked only. No value decoding or registered decoder is provided by this increment.

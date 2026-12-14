# IFC4 SQLite combined header

The private combined fixture uses three independent SQL argument tables and one IFC4 header receiver. It drives the actual description, name and schema source owners, verifies each cursor and receiver ordinal, and asserts all header fields without placeholder records. Its manifest SHA-256 is b9675ee99007f23529d4cdf8676c04c582ea3152ada4f2da0d9f427fa7615ec0.

Optional successor bf932c26d0307af794a58d12a3e264cee204c57e017c557bd6e8e09e43941893 exercises a denied and retried header transfer to the paged snapshot receiver with empty entity extent. SQL indexed rows and snapshot rows remain separate representations.

Rustfmt passes, but neither fixture has been compiled or run. The independent verify-ifc4-sqlite-name-record.py oracle passes IfcOpenShell validation of all three sections and the same field values.

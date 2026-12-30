# Inline register name editing

Named register rows use the retained editable table input. Each rename carries the register, record ID and document revision, and publishes the existing typed rename mutation. A missing row, a mismatched register and a blank name are refused. Counts now use the indexed register length directly instead of serializing the rows into temporary JSON.

The SQLite fixture passed five assertions under `20261226T220910525Z-57692-8rtxr3`. Rust formatting parsed the editor and table integration under `20261226T221110436Z-68456-ohzlku`. The new mounted table, mutation and inverse tests remain pending.

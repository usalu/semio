# DAG native receiving default

DagSnapshot.schema now declares the literal default_text "dag.host_snapshot", supported by the native receiver for named String fields. Removed dag_artifact_schema, which was used only by the old default attribute. DAG_DOCUMENT_SCHEMA and the neutral DAG SQLite fixture's documentSchema both declare the same value.

The receive derive's existing neutral native-path-default fixture explicitly verifies accepted String literal defaults and rejection of an allocating String path default. Source and fixture inspection completed; no heavy or competing Rust compilation was started.

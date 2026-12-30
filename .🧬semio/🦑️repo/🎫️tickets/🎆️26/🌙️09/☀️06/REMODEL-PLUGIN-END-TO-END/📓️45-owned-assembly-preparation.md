# Owned assembly preparation

A complete snapshot field cannot safely be added alone: the artifact mirror, snapshot literals, JSON/DSL/Pack/native codecs, explicit SQLite projection and restoration, TS/GraphQL/proto schema twins, sparse and retained diffs, and child lifetime accounting must all agree. They are intentionally unchanged while the coordinator's native check runs.

prepare_remodeling_component_assembly is a concrete owned-storage step used by set-active-example. It takes actual component geometry and typed occurrences, seeds a private durable child store, validates the resulting complete typed assembly against that store and returns both together as PreparedRemodelingAssembly. Invalid geometry, duplicate identities, bad references or invalid transforms return an error before any owner is handed out. Repeated equal component geometry resolves to the same content-addressed child. The example consumes this preparation, then uses its existing one-mesh projection; the staged children stay in the local owner and do not enter the snapshot.

The neutral mesh fixture drives a Rust law for multiple children, shared content deduplication, reference validity and failed preparation. Existing example integration checks one resulting durable child and original triangle counts/bounds. Independent Ajv and glTF Transform witnesses passed again. The new Rust law and source have not been compiled or run while the coordinator's native check remains active.

This owner is transferable groundwork, not a document persistence boundary. Save/reopen, sparse and retained edits, Model/Viewer instance rendering, selection, and exports still do not preserve or edit these occurrences.

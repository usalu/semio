# Local Folder Bindings Decode Agreement

The authored LocalFolderBindings JSON schema requires bindings. Existing serde decoding likewise rejects an absent bindings field, while the value derive had a container default that treated absence as empty and disagreed with serde metadata. Removed that value default; an explicit empty bindings array remains valid and Default remains available for initializing a new value. The existing native unit law now asserts both JSON decode paths reject an absent field.

The language-neutral local-folder-bindings-cases-dec13.json covers absent, empty, null and one populated binding. Independent Ajv validation against the existing schema passed all four; the source parity assertion failed before the edit (run 20261213T035754684Z-4611-05olkj) and passed afterward (run 20261213T035819545Z-4912-rxje8c). Scoped repo limits passed. The native Rust test was authored but not compiled or run during the active installer.

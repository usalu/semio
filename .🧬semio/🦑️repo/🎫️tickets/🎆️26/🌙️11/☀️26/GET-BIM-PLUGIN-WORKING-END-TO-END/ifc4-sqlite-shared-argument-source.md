# IFC4 SQL Shared Argument Source

Private delta d6b2649eb882f16831180a590042c3ddc608dcf6d17acae7bc98c77558d79b99 introduces a sealed entity-or-header source and adapts the existing SQL scalar owner and entity publisher. Successor 42c0151d8d11058d2b407926eef7a3be3e151fe4d8c8fd6581d62a8587e10fee adapts the existing SQL string owner and publisher. The source reads the value ID from entity argument column 4 or header argument column 3 under the corresponding authenticated cursor; no alternate scalar or text parser is introduced.

Independent IfcOpenShell and SQLite oracles verify-ifc4-sqlite-shared-argument.py and verify-ifc4-sqlite-header-string.py passed for a FILE_NAME unset and a FILE_NAME string example. Rust fixtures stage both new header paths and existing entity callsites but were syntax-checked only. Header aggregation, complex and nested values, CLI model migration and registered decoding remain incomplete.

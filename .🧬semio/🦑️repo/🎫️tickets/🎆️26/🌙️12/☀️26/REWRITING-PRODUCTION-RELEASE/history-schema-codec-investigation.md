# History schema and codec investigation

The failing run 20261231T160912517Z-15366-hg84al reported missing HistoryOpMeta.references in the History codec. The frozen checkout /Users/ueli/.l/3f08/c/fab112d7d17c has neither the field in its schema nor the reference sidecar in its codec. The current schema has the field and the current codec reads and writes its sidecar, so the recorded error reflects mismatched stages rather than an internally inconsistent frozen pair.

Two explicit HistoryOpMeta literals in the conflicts-and-messages unit tests omitted the newly introduced field; they now initialize references to None. A focused static check verified the live schema field, codec sidecar read and write, corrected initializer, and the three language-neutral reference-sidecar fixture cases. It did not compile or execute Rust tests; the release baseline is already compiling and a duplicate native build was intentionally avoided.

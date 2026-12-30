# Import notices after the document owner changes

The natural-file sender previously validated picker selections and reported failures even after the owning editor was gone. A later guest notice or send rejection could also appear in the next editor. The neutral fixture reproduced both outcomes through the real sender in 20261228T141432157Z-32706-xj7f6s while confirming that current documents still receive success and refusal messages.

The sender now checks the existing ownership callback before admission, before forwarding guest notices, and before reporting a rejected operation. It still finishes each started task, and existing per-operation ownership controls whether further files are dispatched. This change scopes the user's notices; it does not assert that a backend operation already in flight is cancelled on every owner change.

SQLite independently reproduced all four lifecycle sequences in 20261228T141624731Z-47072-0lupcv. The combined admission, owner lifecycle and hosted transport suites passed 23 tests in live run 20261228T141507858Z-37194-9ffxev and frozen run 20261228T141527266Z-39599-1g3b9w.

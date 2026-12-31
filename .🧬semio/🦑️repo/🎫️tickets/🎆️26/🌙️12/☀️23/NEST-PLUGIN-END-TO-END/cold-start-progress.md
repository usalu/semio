# Stored document startup progress

The startup cover requested two missing DocumentLibrary localization keys on the first archive progress update, causing localization to throw and startup to treat the stored document as failed. Added English and German progress messages, forwarded locale and formatting values through the shell cover adapter, and extended stored-start and localization tests. Stored data and recovery logic are unchanged.

The repository test-file MCP call timed out after 300 seconds. A direct oracle executed the live starting-cover and localization source with the live schema: known total 2/5 rendered `2 of 5`, and unknown total 1234 rendered `1,234 completed`. Removing only the two newly added schema entries reproduced the original TypeError on the same progress call.

# Folder write browser closure repair

Folder write imported equalByteArrays from hub-outbox, where it is private; the canonical owner is store/🧮️bytes. Updated the consumer to import that owner directly while retaining the hub-outbox ownership helper import. Exact six-entry browser source scan passed with 2,018 files and zero faults/unresolved (20261227T145407619Z-60969-r9xkbn). The focused folder/hub durability Bun suite passed 10 tests (20261227T145433874Z-64104-wv25ch), including expected logged failure cases. No browser release or native build was run.

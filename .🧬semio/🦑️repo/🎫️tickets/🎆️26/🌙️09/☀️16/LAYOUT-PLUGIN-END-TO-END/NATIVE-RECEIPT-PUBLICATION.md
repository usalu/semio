# Native Receipt Publication

The sibling receipt publisher validates the existing Native image receipt schema and exact authored bytes, verifies the live child exclusive lease proof, repeatedly checks its caller's parent custody and retains the parent directory identity. It creates with exclusive no-follow semantics or completes only an existing exact prefix on the same single-linked inode, fsyncs the complete file and directory, and retains foreign bytes. The parent must establish the receipt's custody for this transaction: matching prefix bytes do not independently prove who created a file.

Managed sealed repo test-file passed 1 test and 14 assertions (snapshot 176009f3004b); all 364 used files were unchanged on the live tree. Cases cover absent, partial, complete and foreign content under an actual exclusive writer, with an independent Ajv receipt-schema check.

# Durable Lost-Area Backup

Created `/Users/ueli/Library/Application Support/semio/recovery/g1-m18-lost-20261221T030359Z-9dadd385` with 2 file records, 2 distinct content blobs and 0 directory records. Files and manifest were fsynced; backup and parent directory fsync results: [True, True]. Each source file was checked for changes while read. The live lost area can change after enumeration; compare it again. This local backup does not prove semantic reconciliation or protect against device failure.

An independent fresh read checked both source and backup hashes against the manifest: `.lost.json` and `Cargo.lock` matched, with no mismatch. This is a point-in-time local backup on the same device, not proof of convergence.

# EN 1993 Shared Blob Recovery

The two remove-joint-row local loser versions were recovered read-only from the shared replica blob store by SHA-256. Both hashes verified and each retained record contained an empty `cases` field while every other JSON value equalled its current live fixture. Only the missing field was inserted. Three bounded scans over approximately ten seconds confirmed both repaired fixture bytes stayed unchanged (run 20261211T032431114Z-29260-x9su4e).

Broader replica replay continued: missing before/after fields increased from 12 to 14 across those scans. Two further SHA-verified passes restored 106 and 31 fields, followed by three individual fields when their conflict records arrived. These observations do not establish stable global fixture convergence. Shared blob storage and replica state were not modified.

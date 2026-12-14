# Publication Requote Schema Recovery

Restored only `PublicationRequoteRequest` from the retained tested `pq2101.zip` member `after-0`, preserving the live schema including peer changes. The native reconciliation function admits this request by name.

Live schema SHA-256 before: `b6679b19b70d21d88ea4642f252e460f6d4fa50fff590038437826db651ad130`; after: `f2864120730b1baf12fccaf97a4f8304aa7102d46de1921f6c1b5f9aaeb0ea8d`. The write was guarded by the full preimage hash and immediate byte re-read; parsed structure differs only by the restored definition.

Direct native admission failed before the change with missing schema. Afterward native admission and independent Ajv both accepted one valid request and rejected four invalid requests. The live Products quote replay passed with 32209108992 bytes and journal sequence 4; it also passed before the fix because it tests planning, not the admission path. No journal mutation was performed.

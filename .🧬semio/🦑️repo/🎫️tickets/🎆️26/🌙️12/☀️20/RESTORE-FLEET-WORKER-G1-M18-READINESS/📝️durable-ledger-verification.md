# Durable Ledger Backup Verification

Independently rehashed 13 backup blobs and checked 13 path-and-digest records against the ledger audit, including restrictive file modes; none were missing or mismatched. Together with the two earlier checked backup sets this covers 176 of the 193 distinct ledger path-and-digest pairs checked; 17 were not found in the searched locations. This is a point-in-time byte-preservation check, not semantic reconciliation or protection against device failure.

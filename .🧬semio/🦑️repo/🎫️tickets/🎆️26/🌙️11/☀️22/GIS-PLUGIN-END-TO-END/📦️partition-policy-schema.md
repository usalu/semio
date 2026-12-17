# Partition Policy Schema Alignment

The live directory-backed budget policy declares `hostFloor`, `budget`, and `laneBudget`, while its closed schema still required the removed image reclaim policy and enforced a per-image 32 GiB shard rule. The 96 GiB Rust directory therefore failed validation along with the new policy fields. The schema now declares the three bounded, closed policy objects and validates partition capacities against the existing partition maximum without the obsolete image-only shard condition.

The actual policy passes the repository validator, Ajv, and the complete budget parser; the parser computes 184215928832 partition bytes and 21934112768 headroom bytes. Unknown fields, an unknown meter, and zero maximum lanes are refused by both validators and the parser.

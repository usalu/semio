# Lane retention and replay audit

After the reported collection, q3405a3 was absent. q079d19 had been recreated at 03:12 for semio-os-mcp and held approximately 14 MiB at inspection; its name does not imply the old bytes survived. Shared compiler-unit entry manifests and retention ledgers remain under the Rust store, and the separate default host CAS has a `v1` store. Unit replay requires a matching key and available referenced CAS blobs; these observations do not establish a hit or full recovery of either old lane. Provenance ledger retention also does not by itself retain compiled outputs.

The authored policy retains recently used product lanes for 12 hours and provides a 30-minute restart hold for failed component passes. Live lane claims prevent collection, but ordinary retained lanes can still be selected under host free-space pressure. No general supported operator pin across arbitrary stage gaps was identified. No cache or process was changed in this audit.

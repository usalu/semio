# Cache reclaim admission

The 11:47 host check reported approximately 16.7 GB free and soft disk pressure. The entire active PDF ticket's generated area occupied only 191 MB including the required Python reader environment, fixtures, and live check logs. Removing those files would not solve host pressure and would remove validation inputs.

Managed CAS collection was requested in dry-run mode only (`114759435Z-21118-7yxldb`). It received 256 MiB admission, then requested 2,048 MiB to promote the ledger implementation before starting its scan. I canceled that diagnostic to release its reservation and preserve the pending release's opportunity. No collection was performed. The active release and native retry remain queued through their ordinary admission paths.

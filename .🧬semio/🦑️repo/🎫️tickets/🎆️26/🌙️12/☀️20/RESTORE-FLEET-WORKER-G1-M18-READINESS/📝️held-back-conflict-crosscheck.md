# Historical Digests in Conflict Records

The read-only current `repo replica conflicts --json` response contained 13,892 entries. One of the 18 historical held-back digests, `97844d52887dd49b638ab3089893dba167aa154821de249695dbb9cdd89c25a3`, appeared as the recorded winner digest for the bootstrap authorizer memo file. The same record names `g1-m18` as winner origin but its winner HLC ends in `g1-m14`; this discrepancy prevents treating the record as unambiguous provenance. The digest's blob was not present at the previously checked normal shared blob location. The other 17 digests did not appear as winner or loser digests in this response.

The held-stale, stale-writes, adoption and local-output logs also had no direct digest matches. These checks do not prove data loss or that later content omits the original intent. No conflict was acknowledged and no live file was changed.

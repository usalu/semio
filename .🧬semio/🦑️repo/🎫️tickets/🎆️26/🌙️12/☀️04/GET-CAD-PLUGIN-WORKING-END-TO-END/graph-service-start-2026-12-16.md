# Graph Service Startup Observation

Run `20261216T105434419Z-54111-b95ytc` waited in `source.served` while the host log reported a real 55-second capacity queue followed by admission of 1536 MB. The new service chain observed was 58229 → 58258 → 58323. The earlier 51738/51774/51789 chain was absent at the time of this check, so a current two-service collision was not established.

The client counts non-heartbeat log lines as substantive startup progress, including the capacity admission, but ignores repeated unchanged `source.served` and ordinary heartbeat lines. Its 120-second phase-stall clock therefore can restart after the admission line; total client wait alone is not the stall duration. If its own live service makes no substantive progress for that interval, the client abandons the owned handle and retries. This can restart a legitimate but quiet boot; the observed log does not prove whether the admitted service was making useful work after admission. No process was changed.

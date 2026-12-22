# ad07 Descriptor Final Offload

The active descriptor final is unit-cache key `0198fff28fa0e754799a3013cb4c686790974b4f180def721e61440e80fd58ed`, wrapper PID 59506, lane `qb65096`. After a remote cache miss and a 3,072 MB local growth wait, its first recorded fleet offer ended in `infrastructure: the cache health endpoint returned HTTP 503`, 14,128 ms, at 1797840494963. No worker was selected or action dispatched in this recorded offer. There was no preceding offload journal event for its initial placement, so that earlier decision is not attributed here. The event is a current owned health observation, consistent with the earlier kernel endpoint outage, but does not identify which upstream hop produced the status.

The local fleet facts metadata remains generation 13, publisher `g1-server`, with one candidate and unchanged `checkedAtMs` 1797838362599. No newer attested alternative has been observed. The documented `remote-cache status` observation can trigger a facts and identity refresh on success, so it was not invoked for this read-only check; the running unit’s own health event supplies the current endpoint observation. No separate retry, source, guard, facts or process change was made.

Evidence: `20261221T080705804Z-63394-t0ea6t`, `20261221T080749018Z-65994-4a31o6`, `20261221T080817523Z-67579-vsnrvl`.

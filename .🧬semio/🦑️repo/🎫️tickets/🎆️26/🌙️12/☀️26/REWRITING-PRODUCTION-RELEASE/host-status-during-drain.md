# Host status while draining

The active b1e3 resident descriptor for PID 35916, tag 2c4ce0d79383, reported raw implementation d5aa0efd… and execution fe35d007…. Status probes at 08:44:51 and 08:45:00 UTC returned undefined while an existing plan continued.

The host log records reload-draining toward 267c7f9c… and shutdown reload at 08:42:17.282 UTC, before both probes (20261227T084621822Z-78922-onpkc9). A direct read-only wire probe at 08:45:57 found the matching descriptor marked stopping:true and the exact socket missing, with connect ENOENT and no frames exchanged (20261227T084557127Z-77879-jbb4tn). This is consistent with the service drain path closing its listener while retaining active plan connections until their consumers finish. The status client treats the unavailable socket as undefined.

The evidence does not indicate oversized frames, a busy refusal, or a protocol mismatch. The direct socket result independently establishes the later observation; the prior observations follow the recorded drain transition but did not separately capture its socket error. No fix is proposed for this expected drain behavior. No service or release was stopped, restarted, or modified.

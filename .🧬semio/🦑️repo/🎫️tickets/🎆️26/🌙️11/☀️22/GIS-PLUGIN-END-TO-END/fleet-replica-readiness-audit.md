# Fleet and replica readiness audit

At 19:20 UTC the fleet host view reported 47 queued and 13 registered workers. Among the seven sampled free hosts, g1-m02 and g1-m11 advertised remote slots; m02 readiness was stale by approximately three minutes, while m11 readiness was approximately 52 seconds old. g1-m18 advertised slots but its worker explicitly withheld cargo and run. The other free samples did not advertise remote slots. The worker report timed out its reader after five seconds, so the view is incomplete and is not proof of global eligibility.

The observed m11 1,279/1,280 MB refusal and cut age changes do not establish an actionable bug or a different safe eligible worker. Treating host-free as remote-ready would bypass the readiness contract. An ordinary `repo replica status --json` produced no answer within about 15 seconds and the read-only request was cancelled; this does not identify a daemon cause or prove stalled publication. No worker, build, daemon, or fleet configuration was changed.

Evidence: fleet status sections workers and hosts sampled at 19:20 UTC; triggered run 20261220T191754337Z-59474-ks6g2k.

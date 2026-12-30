# Fleet placement audit

The operation budget controls execution and the any-worker retry only after candidates have been attempted. In remote-operation/🔌️client/🟦️.ts:169-182, if all ranked ready workers have known headroom below the requested budget, selection reports demand and immediately returns no-room before the retry loop. Lines 206-215 enter the any-worker waiting pass only after an attempted worker was declined for a momentary reason. Thus a 1200-second budget does not force waiting in the all-excluded case.

TimeoutNaNWarning was observed in the reported run but its source was not isolated from this read-only trace; do not infer that it caused the no-room result. A regression should distinguish all-known-insufficient candidate selection from transient worker refusal and assert a finite timer and the desired queue policy using the client ports and a fake clock.

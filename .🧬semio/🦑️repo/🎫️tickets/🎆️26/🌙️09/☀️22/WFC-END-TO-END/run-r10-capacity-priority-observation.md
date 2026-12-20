# Capacity Priority Observation

At 20:11:35 the MCP build request M6fQMGXFOLbuMkpZOVcfGw, PID 3856, appeared first in the public queue with 640 MB need, zero shortfall and a queue-order decision. At 20:12:14 it was no longer queued and held a 640 MB grant with fits/room admission. Therefore the mismatch was observable over at least the sampled interval but did not remain a permanent admission failure. The stored grant priority was batch, which does not establish whether an externally marked top priority was consumed during a prior decision.

The native evaluator has a light-lane branch that can park small requests with queue-order when a lane loan is active; status observations do not prove that condition caused this particular wait. No priority-handoff defect or exact cause is established from the samples. No resource state was modified.

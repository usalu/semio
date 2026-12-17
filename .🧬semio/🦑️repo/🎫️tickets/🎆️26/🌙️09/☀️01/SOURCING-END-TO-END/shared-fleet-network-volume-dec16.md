# Shared Fleet Network-Volume Admission

At about 19:45 Berlin the repository fleet summary query succeeded with local counters. The detailed worker query returned an explicit macOS network-volume consent condition. The reader reports that attempts to open the shared fleet store wait for that consent and that it skips the fleet rather than blocking its normal status command. There is no verified available worker from that result.

The task stays on the native local route with remote execution and the compiler's remote cache tier disabled. There was no request for consent, remote execution, or change to host privacy settings. The active route continues to reuse exact local compiler units. The reported network-volume behavior can account for an indefinite open on that store. The concrete path in each sampled wrapper remains unidentified, so this finding alone does not establish a common pathname or prove that the local FIFO regression reproduced the live incident.

Keep shared-store access out of the compiler wrapper's synchronous path. Reuse an independently timed reader with an explicit unavailable result. Preserve local verification and compilation when that reader does not return. Keep worker scheduling health and unit-cache availability separate. [Parent supervision](wrapper-preflight-supervision-design-dec16.md) [Wrapper trace](unit-wrapper-stage-trace-dec16.md)

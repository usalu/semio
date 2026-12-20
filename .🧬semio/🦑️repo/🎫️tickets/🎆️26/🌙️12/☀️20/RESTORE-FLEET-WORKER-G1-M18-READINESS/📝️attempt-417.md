# Native Attempt 417

At 19:43 UTC on 2026-12-20 the readiness and agent heartbeat files were fresh, and the readiness process was alive. The persisted state had advanced to native attempt 417, which ended at 19:42:52 UTC with exit 1, classified `source-transient`, and scheduled another attempt at 20:02:52 UTC. This supersedes the earlier observation of attempt 416: the loop did try again while replica catch-up was ongoing.

The recorded tail shows multiple candidate green generations rejected by the machine signing requirement, a timed-out heal claim, and the live-tree promotion/adoption refusal. The generic signing refusal does not establish which executable or verification condition failed. Keep the existing signing verification; diagnose with the normal release verification path after a consistent source snapshot is available. The general readiness standing is not proof this attempt succeeded.

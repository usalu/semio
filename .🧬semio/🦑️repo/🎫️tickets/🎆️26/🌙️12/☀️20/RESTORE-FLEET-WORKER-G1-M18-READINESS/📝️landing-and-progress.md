# Landing and Replica Progress

At the latest replica status, the native daemon remained running and the store was reachable. The incoming queue had fallen to 27,522 items; the shared-source verification timestamp was still absent. Reported free space was approximately 34.3 GB. The replica has historical refused paths, including paths exceeding the supported length; these must be assessed separately from the active incoming queue.

The guarded `repo land` workflow copies source files under its stage directory. Putting such a stage under this ticket would violate the ticket path and source-copy restrictions; more importantly, an unconverged checkout cannot yet establish that a source edit starts from the latest remote content. The busy-promotion defect and failing tests are recorded in the promotion investigation. No source change has been applied over the pending replica work.

The hostname command requires an interactive privileged confirmation. The native-stage failure, signed artifact rejection, incomplete replica verification, and the requirement to verify readiness after catch-up remain open. The worker-status service was restarted and responds, but has not been tested through a reboot.

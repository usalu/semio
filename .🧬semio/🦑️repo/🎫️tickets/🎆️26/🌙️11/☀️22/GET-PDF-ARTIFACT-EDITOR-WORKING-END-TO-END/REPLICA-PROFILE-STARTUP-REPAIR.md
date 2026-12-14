# Replica Profile Startup Repair

Restored the missing daemon profile watcher against the authored Profile, ProfileRequest and ProfileResult schema. It claims requests by rename, validates the closed request and safe identifier, captures CPU through the owning process inspector, writes profile and result, and reports malformed requests and failures bilingually. It stops polling on the daemon signal and disconnects the inspector after completion or cancellation. Invalid identifiers receive a safe generated result identifier.

The focused test first failed on the missing module. After restoration, repo tools exec --light bun -- test on the profile test passed four tests and 11 assertions: single claim, valid output, malformed request, aborted request, actual Bun inspector sampling and cancellation, and watcher shutdown. No replica restart or join was performed.

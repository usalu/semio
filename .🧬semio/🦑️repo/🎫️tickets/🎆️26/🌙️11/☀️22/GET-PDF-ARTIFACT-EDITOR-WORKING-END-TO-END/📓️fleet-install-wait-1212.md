# Fleet Install Claim Wait

The official run 20261212T065304279Z-94372-qz9629 emitted approximately 94,000 repeated fleet wait messages before its local scheduler was built and published. The exact server replies were not recorded, so the specific cause of this run cannot be established from the log.

An immediate lapsed or timeout await could cause a tight claim loop and repeated messages. The install claimant now spaces immediate retries by at least 250 ms, bounded by its deadline, and emits held-owner notices at most once per 25 seconds. Stored claim responses attempt a verified restore and fall back to local installation if no usable manifest exists, without claiming another machine is building. The ownership grant, heartbeat, release and verification paths remain in force. SEMIO_FLEET_FETCH=off is the existing local-only switch.

The neutral claim-wait fixture validates against its JSON schema with Ajv; its expected wait count is independently checked with SQLite. The focused test passed 15 assertions in run 20261212T071245443Z-7018-2gx2ev. The existing two-machine claim and restore test passed 5 assertions in run 20261212T071253107Z-7137-4f7ypk. The live official run was not modified.

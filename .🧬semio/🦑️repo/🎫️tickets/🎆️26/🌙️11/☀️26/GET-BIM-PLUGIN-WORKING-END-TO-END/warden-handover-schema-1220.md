# Warden handover wire contract

The handover implementation consumes OwnerClaim, Ready, Arm and Armed definitions on import, while its local wire schema contained only Ready. Added closed OwnerClaim, Arm and Armed definitions and bounded the shared start identity. These match the existing private-channel ready/release/armed exchange, including exact child and owner identity.

Updated the older offer test and its spawned child fixture to follow the current armed receipt, and added negative schema vectors. Focused repo Bun run 20261220T170423317Z-27760-gmu6fa passed 18 tests and 144 assertions, including independent SQLite decision checks and spawned IPC. This validates the handover segment; it does not establish that all other development-launch imports succeed.

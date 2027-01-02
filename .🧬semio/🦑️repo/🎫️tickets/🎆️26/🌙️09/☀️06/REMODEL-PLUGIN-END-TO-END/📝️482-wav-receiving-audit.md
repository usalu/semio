# WAV receiving preflight

Live WAV schema snapshot declares 📥️receiving.rs unconditionally at line 371, but that path is absent. Its parent SHA-256 is 75f731708c1f509a2c750a41df298cf9f512a98cfbeb06ff0d234ea4af1466c7 (37,560 bytes). Authorized read-only g1-m14 and g1-server reads both match that parent and agree on receiving.rs SHA-256 67db82a9cb23aae3d7b15e29867f673f8333ee2d611f50d85064657679ab6192 (5,814 bytes). This is strong evidence of an omission but matching peers do not independently establish version custody.

The current 482 log contains no WAV package/admission line; exact release closure membership remains unproven. No source was changed or build interrupted.

## Recovery

The local parent and both peers match the stated 37560-byte parent hash. Both peers returned identical 5814-byte receiving module at SHA-256 `67db82a9cb23aae3d7b15e29867f673f8333ee2d611f50d85064657679ab6192`; it was restored with an exclusive absent-file write and verified on readback. The parent declares the module and defines `WavData`, `WavChunkRef`, and `WavSnapshot`, the recovered module’s implementation targets. No build was started.

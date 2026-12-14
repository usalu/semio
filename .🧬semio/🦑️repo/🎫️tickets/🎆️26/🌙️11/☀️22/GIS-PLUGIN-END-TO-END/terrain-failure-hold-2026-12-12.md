# Terrain Failure Hold

The acceptance runner can keep a failed standalone Terrain supervisor alive briefly for local diagnosis. It only holds after a failed `gis3d` or `gis3d-deep` stage has finished. The opt-in file is `🗑️generated/gis3d-failure-hold.json`, with `{"origin":"http://127.0.0.1:PORT","expiresAtMs":EPOCH_MILLISECONDS}`. The origin must exactly equal the selected loopback playground origin; expiration must be in the future and at most ten minutes away. Removing or invalidating the file releases the hold, as does expiration. A later marker cannot extend the originally accepted deadline. The failure exit status remains 1.

Three focused tests passed for failure-only gating, matching origin, removal, invalid or excessive deadlines, and release. The runner passed Node syntax checking. No marker, browser, or server was created by this change; the live supervisor route still needs its own physical check.

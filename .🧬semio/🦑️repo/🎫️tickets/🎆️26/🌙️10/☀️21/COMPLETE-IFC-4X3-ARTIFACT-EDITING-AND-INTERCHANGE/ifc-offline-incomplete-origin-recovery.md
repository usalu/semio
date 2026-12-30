# Recovery when both the offline entry and the origin are unavailable

R331 handles a stalled origin with bounded recovery, but an immediate upstream HTTP 503 with no cached entry initially exposed the upstream response directly. The browser received an empty page without cache or recovery guidance. The focused case reproduced this with the exact R331 package in `20261230T082254769Z-74153-2ebljk`.

The proposed follow-up returns the existing bilingual no-store editor recovery page when the origin request fails or responds with a server error and the verified cached shell is incomplete. An origin 404 still passes through. If the healthy exact origin returns, navigation repairs the entry as before.

The isolated worker overlay compiled under strict TypeScript in `20261230T082324928Z-75801-8islwb`. The candidate `29d63cb0eb46caf361507fd2e357d9477d4b7f1d83247e9a729a4ab542268a88` passed the new failure case, the release consistency test and the entry repair test in `20261230T082341782Z-76680-3y2bq8` with 34 assertions. The combined release and ordinary source installation remain separate steps.

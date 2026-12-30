# Open Draw while checking offline storage

Before showing the download notice, first visits waited for CacheStorage to open. A pending storage probe therefore delayed access to Open online. The controlled fixtures reproduced the missing action for probes that later succeeded or failed.

The launcher now offers Open online during the optional first-visit storage check. A late result cannot restart the download or launch the editor again after online opening wins. Where the service-worker API is absent, the launcher skips the unused CacheStorage probe. All 79 focused launcher and offline tests passed. A controlled release passed independent inventory checks, temporary digest-pinned promotion, and installed-byte verification.

The [text input method fix](draw-text-ime-dec30.md) keeps the Draw editor open across active IME composition, including key and input events that omit the composition flag. The overlay checks provisional over-limit text at composition end. Fifteen mounted tests passed. The updated overlay also compiled in an isolated Vite probe with ten other authored modules. Real IME interaction remains unverified.

The [desktop text release probe](draw-desktop-text-release-dec30.md) passed six controlled checks, including preview and wrong-version refusal. The touch and pen text-on-path browser journey remains open. The [release dependency recheck](draw-join-verification-scopes-dec30.md) records the shared custody work status and still-running build receipts. The actual Pages checkout remains at the previous preview.

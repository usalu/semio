# Native Locale Authority and Relaunch

The held shell locale resolution reads `SEMIO_LOCKED_LOCALE` as an explicit lock, then stored preference, then the host locale. Set `SEMIO_LOCKED_LOCALE=en` in the native renderer process environment; `en` is supported and the explicit lock wins. Missing all three yields the observed `missing explicit shell locale authority`. This does not rely on an implicit default.

The repository native playground route checks model freshness, publishes the native runtime, always calls `buildPlaygroundNativeHost`, then runs the native entrypoint. Its documented arguments offer no `--serve-existing` switch; the ticket’s existing serve-existing path is React-specific. Repeating the normal held launcher with the locale environment may reuse compatible warm Cargo units but still enters owner preparation and build/admission. No claim is made that direct execution of the pinned binary is an owned equivalent.

Evidence: shell `🎛️prefs/🔑️storage-prefs-and-i18n/🦀️.rs:409`, `⏳️async/🔑️storage-prefs-and-i18n/🦀️.rs:13–20`, repo `🎛️commands/🛠️dev/🎮️playground/🟦️.ts:373–410`. Source inspection only; no process was changed.

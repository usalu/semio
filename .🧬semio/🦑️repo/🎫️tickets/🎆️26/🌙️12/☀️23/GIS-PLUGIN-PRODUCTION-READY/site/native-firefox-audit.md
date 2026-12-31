# Native Firefox candidate smoke audit

The installed `/Applications/Firefox.app/Contents/MacOS/firefox` exists and is executable; its bundle reports 162.0.2. The native BiDi runner creates a separate profile and local server, exercises map GeoJSON and terrain ASC imports, saved-document counts, GIS service-worker cache, disconnect/reload and screenshots. Prior ticket evidence reports Firefox 162.0.1 passed origin-disconnect reopen on older bytes; this is not evidence for the channel-29 candidate.

After the Chromium gate and using free ports, run `repo capacity run --memory=1024 --cpu=1 -- repo tools exec --light node -- <ticket>/site/native-firefox.mjs /Applications/Firefox.app/Contents/MacOS/firefox <candidate> <ticket>/🗑️generated/site/firefox-native 7332 9228`, with paths passed as separate quoted arguments. It does not independently assert channel, Stdio cache or activation, or semantic contents of the reopened document. Preserve the separate strict HTTP channel check.

No browser or build was launched in this review.

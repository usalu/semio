# Browser executable preflight

The ticket runners default PLAYWRIGHT_BROWSERS_PATH to the repository cache .🧬semio/🦑️repo/⚡️cache/tools/ms-playwright before importing Playwright. The current environment does not override that variable. Installed @playwright/test and playwright-core report 1.64.1, with the following expected revision executables present in that cache:

- Chromium 1248, Chrome for Testing 156.0.8078.4: chromium-1248/chrome-mac-arm64/Google Chrome for Testing.app/Contents/MacOS/Google Chrome for Testing.
- WebKit 2370, version 27.2: webkit-2370/pw_run.sh.
- Firefox 1555, version 157.0: firefox-1555/firefox/Nightly.app/Contents/MacOS/firefox.

The verifier prefers SEMIO_REMODEL_FIREFOX_EXECUTABLE when set, otherwise /Applications/Firefox.app/Contents/MacOS/firefox on macOS if present, and falls back to Playwright Firefox when neither is available. The override is unset; the system Firefox executable exists and its Info.plist reports 162.0.2. The Chromium headless-shell 1248 directory also exists; shot-workspace explicitly requests the full chromium channel.

No browsers were started, so executable presence and package metadata do not establish launch, graphics or BiDi functionality. If provisioning is later necessary, the registered interface is repo tools exec --light playwright -- install chromium webkit firefox; repo tools setup chromium is the dedicated Chromium setup route. No package install was started.

# German Locale Persistence Browser Fixture

The existing headed German editing check covers localized Bucket and history, but does not reload the shell. This isolated browser fixture seats English and then German through the public Settings control, verifies the accessible Werkzeug and Farbeimer controls, reloads, and requires those German names again without reseating the locale. It then selects English and verifies Tool and Bucket survive a second reload. The browser context uses `en-US`, so its default cannot explain the German reload.

The source labels are declared by Raster terminology and the tool declaration; the shell reads stored locale before browser language. Syntax parsing passed in `20261213T172909136Z-60338-x9a4ga`. No browser was started, so persistence remains unverified. A locale-locked preview cannot exercise this preference.

```sh
repo tools exec --light bun -- '.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/RASTER-PLUGIN-END-TO-END/german-locale-persistence-browser.ts' http://127.0.0.1:6186
```

## Headed result

Run `20261213T174828586Z-16004-zvtphi` passed on 6186 in a fresh en-US Chromium context. The shell showed Tool and Bucket in English, then Werkzeug and Farbeimer after Deutsch. The German controls survived a reload without reseating the locale. The same context switched back to English and preserved that choice after a second reload. The isolated browser closed cleanly.

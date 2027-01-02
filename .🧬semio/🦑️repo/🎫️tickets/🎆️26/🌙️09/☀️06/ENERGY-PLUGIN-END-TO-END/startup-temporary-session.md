# Browser startup without service workers

The Pages boot script tried to attach a rejection handler to the result of a short-circuited registration expression. When the browser exposed no service-worker API, startup stopped before showing a localized warning or loading the editor. A synchronous registration refusal escaped the same handler.

The boot script now registers conditionally inside its failure boundary. An unavailable or throwing service worker enters the existing temporary session, which gives the user a localized notice before the editor starts. The storage readiness timeouts clear after either completion path. An existing worker controller remains the source of the saved-document decision.

The original managed Chromium run failed to reach the notice in `20270101T051530132Z-23504-mtc38j`. After the production fix, the loopback fixture also needed its HTML response to declare UTF-8 so Chromium could assert the real German string without decoding corruption. The installed Pages HTML already declares UTF-8. JSDOM independently confirmed the exact two refusal cases, a single startup and a German alert without a saved-document link in `20270101T051641067Z-26328-sha75w`.

Chromium, Firefox and WebKit each passed eight recovery cases in `20270101T051741371Z-28780-0makx0`. In both temporary-session cases, the fixture editor loaded once with no uncaught error, no saved-document link and no eager prefetch. The static-site and generated-worker checks passed 24 tests and 161 assertions in `20270101T051641046Z-26329-3wxzjw`. The current Energy and site-publisher source-cut check passed in `20270101T051741372Z-28779-uiak3a`. These browser checks exercise the boot generator with fixture assets. The release candidate and its installed upgrade behavior remain unverified.

# Draw recovers offline readiness after eviction

If a previously verified offline cache lost an asset, its controlling worker reported the miss and repaired foreground requests when possible. The page cleared its readiness claim but never asked the worker to reconfirm the cache. Even a successful foreground repair left the page unready until reconnect or reload.

A miss from the existing verified controller now invalidates the readiness claim and requests one refill. Further misses before the next confirmation are ignored by this trigger. The worker's current refill, pause, digest verification and version rules still apply. The page only reports ready after the verified controller confirms the whole release is available again.

- The source-driven mounted readiness fixture was red before the change. Three consecutive misses from the current controller sent no request. The current case expects one refill, while an unprepared page and a different worker send none. Red run `20261230T042246386Z-91559-zmka2t`.
- Startup and worker suites passed 168 tests. Run `20261230T042354805Z-28558-nbzuq8`.
- The synthetic installed Vite release executes its packaged boot and worker in connected Node/JSDOM realms. It begins ready, remains unready after a temporary core error, confirms readiness after reconnecting, then recovers an evicted fallback from exact verified bytes and becomes ready again without a reload or manual refill. A tab outside the worker scope receives no messages. Stage, receipt-pinned promotion, installed-byte checks and packaged integration passed in run `20261230T042354802Z-28557-3lhd1w`.
- Native source rebuild and browser acceptance of the current production package remain outstanding.

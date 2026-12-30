# Draw deep-link recovery during release updates

The worker previously returned the origin’s HTTP 404 page for an unknown navigation path. On GitHub Pages that HTML is the public fallback for the currently deployed release. An older worker could therefore control a tab opened with newer fallback HTML, even though its release manifest and known assets remained pinned to the older version.

The controlled worker now discards the origin’s 404 response and uses its own verified app fallback as it already does when the network is unavailable. The requested URL stays in place. Successful network responses, redirects and transient 5xx responses retain their existing handling for unknown navigation paths. Named inventory assets still follow their own pinned path and ordinary non-navigation fetches stay outside this fallback.

The neutral `navigation-fallback.json` fixture exercises a deep URL whose origin serves HTML for another generation, a successful external page on the same origin, and a 503. It runs the actual staged worker against a loopback HTTP server and checks cached shell bytes against the installed inventory with Node crypto. The first path returned the unrelated origin 404 before the fix. All 98 launcher and worker tests passed across 18 files afterward, including offline deep-link recovery.

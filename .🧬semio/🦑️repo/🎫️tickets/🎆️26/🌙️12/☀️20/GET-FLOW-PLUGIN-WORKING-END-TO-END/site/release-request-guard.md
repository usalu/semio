# Release request failure guard

The publisher defines immutable assets under `r/<release>/` (`🌐️site/📤️publication/🟦️.ts:229,277,340–341`). Candidate acceptance now supplies the checked release to both the main and independently imported browser contexts. Their request guard reports same-origin 4xx under that exact release prefix as well as its prior same-origin 5xx and non-cancelled network failures. Unversioned application routes and another release’s 4xx remain excluded; explicit `net::ERR_ABORTED` remains excluded.

Chrome dry-run fixture was changed first and failed as expected (run `20261226T205536645Z-64327-odaxtn`, missing 404 observations). After implementation it passed (run `20261226T205700333Z-74747-kctb6e`), covering release 403/404, another release’s 404, an unversioned app 404, 503, network failure and cancellation. The test is a stand-in and does not claim a real release browser pass.

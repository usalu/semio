# Selected-volume startup

The earlier package begins its volume request inside model preparation after the viewer attaches. A cold Chromium sample on port 18843 with 4× CPU throttling, 150 ms latency and 200,000 B/s reached controls at 5,045 ms, attached the viewer at 5,277 ms, started the 1:100 request at 5,309 ms, completed it at 6,214 ms and reached the first ready frame at 7,872 ms. This single sample establishes request ordering, not a performance estimate.

The direct model route now starts the selected authored volume after its validated direct row is published, with the route's cancellation signal. The viewer joins the existing part cache and remains responsible for visible loading errors and retry. A change of route or scale withdraws the warm reader; an already joined viewer remains independent. Missing and unavailable scales do not cause another scale to be fetched. Full assets and non-model routes retain their existing behavior.

The language-independent scenarios are in `selected-volume.feature`; `selected.test.tsx` verifies early initiation, a shared viewer, both cancellation outcomes, failure and retry, and refusal to substitute a scale. Node zlib independently supplies the fixture header. The focused suite passed 5/5, and the direct-detail, mount-archive and grid-scroll integration suites passed 33/33. The React typecheck passed.

`waterfall.cjs` accepts one or more exact release origins, alternates origins across three cold samples by default and records viewer attachment, selected part transfer and first frame. It asserts exactly one 1:100 volume request before ready. Use `STAFFAGE_BENCH_SAMPLES` to set the sample count.

The paired exact-package run used the same throttling and three alternating samples per origin. Median old to new: viewer attachment 5,257 to 5,249 ms; volume fetch initiation 5,289 to 5,095 ms; `requestStart` 5,333 to 5,352 ms; volume response end 6,173 to 6,192 ms; first ready frame 7,821 to 7,666 ms. Fetch initiation moved 194 ms earlier, but the browser queued it longer and the measured network transmission did not start earlier. The 155 ms first-frame difference in this small sample is observational and cannot establish causation. All samples requested only the 1:100 part.

The exact candidate's `routes.cjs` passed in Chromium and WebKit: the direct 1:50 route requested only 1:50 and reached ready; the 1:999 route requested no volumes and reported unavailable. Neither requested the manifest or produced page errors. The candidate entry was `/assets/🌐️-Bnh_MfNQ.js` and the manifest `/assets/🔣️.json-BTHZRIFZ.js`.

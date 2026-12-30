# Draw install release evidence

The release pack now places the web app manifest and both install icons in its startup inventory. An offline worker regression first reproduced a missing manifest when network access was cut before background refill. The combined release and worker suites passed 19 tests after the change, with typed manifest and PNG responses and an offline launch request.

The independent production inventory checker now verifies standalone display and relative root scope, exact icon sizes and content type declarations, the PNG headers and dimensions, offline startup membership, and both launch pages' manifest and Open Graph image references. The controlled candidate passed staging, pinned promotion, and the same checks against the installed directory. Independent negative cases rejected wrong start URL, altered 404 share metadata, incorrect PNG dimensions, and an icon missing from startup.

The current Pages checkout still contains the prior preview. The full WASM and frontend jobs are active in host-memory admission. The remote companion test reached its Cargo test target on g1-m17 and remains live. It has not reported a test result. Mobile home-screen installation and the production browser journeys remain unverified.

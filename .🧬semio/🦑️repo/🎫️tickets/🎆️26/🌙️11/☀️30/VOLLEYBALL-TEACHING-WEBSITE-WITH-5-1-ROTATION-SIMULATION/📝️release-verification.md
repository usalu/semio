# 🏐️ Volleyball Website Release Verification

The repository site provides the indoor 5‑1 and beach simulators, player roles and formations, rally decisions, seven cameras, and English and German teaching content. This pass made player compilation a build step, aligned the setup explanation with the chosen net height, repaired language-gate focus and malformed routes, and made match sharing work when the clipboard is unavailable. The release includes a canonical URL and the sitemap advertised by its crawler policy.

## Verification

- The final Vite release built successfully. The static output contained 93 files and 9,945,668 bytes. Its longest absolute file path in this build was 236 characters.
- The site suite passed 507 tests in 10 files. Eight checks ran in Chromium against the release. They covered every main page and an active session across desktop, tablet, portrait phone, and landscape phone sizes. They also covered indoor and beach 3D rendering, camera changes, seeking, scoring, undo, manual link copying, same-tab session switching, fresh-context replay, and the sitemap.
- The domain suite passed 325 tests in 12 files, including the neutral player document and figure sampler regressions.
- Both TypeScript projects passed. The site check passed after refreshing the stale generated framework manifest from the validated Rust projection.
- The independent Chrome axe-core scan found zero violations on localized routes and the indoor session at three viewport sizes on the baseline release. The final artifact passed the indoor-session scan again at all three sizes. The first-visit screen presents two individually tagged language sections and leaves the root language unset. Axe reports that root as the sole gate finding.
- Verification ran on macOS. The new browser target uses the existing repository artifact reader and Playwright toolchain. The ordinary repository graph worker stalled, so the pinned Vite and Node/Vitest tools ran through the repository registry for these checks.

See [scene verification](📝️scene-release.md), [net height](📝️net-height-release.md), [site flows and accessibility](📝️site-flows.md), [session sharing](SHARING.md), and [manifest verification](📝️manifest-verification.md).

## Publication

The intended URL is `https://volleyball.semio-tech.com/`. The queried A, AAAA, and CNAME records returned no data. The repository has an architecture course Pages release for a different hostname. The connected Sites inventory contains an earlier volleyball tactic trainer under a separate URL with no custom domain. No publisher targeting the volleyball hostname is configured in this checkout. The ticket remains open for publication and public HTTPS verification.

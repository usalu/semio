# Pages production substrate audit

No actual compiled Flow candidate or deployed response was available to this read-only audit. The following conclusions apply to the shared publisher and current authored delivery paths; the real candidate must still be inspected and tested on the Pages-equivalent server.

## Confirmed conditional hub-worker scope gap

The shared publisher hashes the built asset manifest and moves every built file under `/r/<release>/` (`🌐️site/📤️publication/🟦️.ts:267–282`). The React shell host imports its plugin-module service worker as a Vite worker URL (`🧑‍💻dev/🪝️host-ports/🟦️.ts:11–14,32–46`). When a hub-backed plugin source actually starts, it registers that emitted URL with scope `/` (`🔌️plugin/📇️registry/🌎️hub-source/🟦️.ts:165–183`). A nested worker script cannot claim the root without an HTTP `Service-Worker-Allowed: /` response header; the development Vite plugin adds this header only through `configureServer` (`🧑‍💻dev/🔌️vite-plugins/🟦️.ts:60–72`). See [MDN on worker scope](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Service-Worker-Allowed). Static GitHub Pages does not offer a repository-file mechanism for this custom response header; see [GitHub community discussion](https://github.com/orgs/community/discussions/54257). Thus a nested released worker served by ordinary Pages cannot register at root.

This is not evidence that local-only Flow first visit fails: the shell constructs the source only when `hubEnv` exists, and the static bundled plugin sources answer locally first (`ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts:68–95`). A Pages site with no same-origin hub also lacks the hub service itself. Treat it as a hub deployment limitation unless that feature is required for this release.

A complete fix would publish an explicitly owned root-scoped worker entry and make registration point to it, retaining the release-specific script and imports and applying destination ownership and atomic-install rules. Verify actual emitted script paths, MIME, candidate receipt and HTTP bytes. Exercise fresh registration and root-scope activation without the dev header, then promote two successive releases with an existing controlled tab and confirm new tabs and updated workers use the intended version while the old release remains available. Do not copy a worker blindly: module imports and cache coherence must follow the actual bundle.

## Routing, isolation, and caching evidence

A single editor is generated at root and assets receive an absolute `/r/<release>/` base; root domain deployment is therefore required for that published form. The generated runtime-base metadata supports route pages; it does not make these absolute release paths project-subdirectory safe. `.nojekyll` and `404.html` are generated. Validate actual HTML and worker URLs from the candidate rather than relying on a synthetic fixture.

The local Pages stand-in explicitly serves no isolation headers (`site/serve.ts:1`). The shard worker documents message heartbeats as unconditional, with SharedArrayBuffer only an optional accelerated path (`🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts:29–36`). This supports that specific fallback only; it is not proof every Flow worker operates without isolation. Chrome first-visit and real worker/error tests remain required.

The hub worker calls `skipWaiting` and `clients.claim`, and intercepts its plugin module-store route rather than precaching all app assets (`🌎️hub-source/👷️service-worker/🟦️.ts:28–47`). The ticket static routes use digest-named compressed parts in Cache Storage, not a service worker (`site/routes.js:1,133–140`). Immutable release paths and retained releases reduce mixed-version risk, but the synthetic rollover test is not a real Pages cache/update verification. Test repeat visits and rollout with old and new clients using the real candidate, including headers and part fetches.

Source inspections: `20261227T054725779Z-89932-6ezirt`, `20261227T054757386Z-91214-lcfvpb`, `20261227T054813313Z-91956-xnufhi`, `20261227T054831099Z-93058-s1xx6v`, `20261227T054847686Z-93837-l63k7c`. No build, Pages write, worker registration, or deployment was performed.

## Deployment branch verification, 27 December 14:44 UTC

GitHub Pages reports a public, built site for `usalu/flow.semio-tech.com`, served over enforced HTTPS at `flow.semio-tech.com` with the root of `⛳wip` selected (`20261227T144409563Z-89371-4h8eiw`). The designated local checkout is clean on that same branch tracking its origin and the CNAME matches. The local checkout has no official publication receipt or .nojekyll yet (`20261227T144424715Z-90047-p1do1o`). The eventual accepted static promotion should target that checkout root. The read-only configuration check did not change GitHub or the checkout. [GitHub Pages configuration](https://github.com/usalu/flow.semio-tech.com/settings/pages).

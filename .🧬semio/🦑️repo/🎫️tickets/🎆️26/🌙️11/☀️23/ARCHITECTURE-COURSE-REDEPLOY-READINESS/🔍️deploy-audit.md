# 🔍️ Deploy Audit: Architecture Course Site and Proctor Stack

Read-only static audit. Nothing was run: no `docker`, `caddy validate`, or `repo` command. Every finding below is from reading the files named. Items marked **verify** need a live check before go-live.

Path prefixes used in the table:
- `D/` = `🎓️teaching/🏛️architecture/📚️course/🚀️deploy/`
- `C/` = `🎓️teaching/🏛️architecture/📚️course/`
- `P/` = `🎓️teaching/🛂️proctor/`
- `W/` = `.github/workflows/architecture-course.yml`

## Findings

| # | Sev | file:line | Defect | Suggested fix |
|---|---|---|---|---|
| 1 | high | `C/🚀️deploy/🔣️.json:6` (`"legal": {}`); `C/🚀️deploy/🟦️.ts:312-317`; `C/⚖️readiness/🟦️.ts:60` | No imprint and no privacy notice are linked. Learner names, pseudonyms and run data are stored (`C/README.md` backup section). The readiness gate only prints a WARNING, so the site can go live without either page. | Make both URLs required in `publish --configuration=release` and in `deploymentDrift` (throw, not warn). Fill `imprint` and `privacy` before go-live (DDG §5 for the imprint, GDPR Art. 13 for the privacy notice). |
| 2 | high | `C/📚️course/🟦️.ts:4-6` (quizzes imported with solutions); e.g. `C/⚡️energy/🧲️physics/❓️quiz/🔣️.json`, `tasks[0].items[*].category` and `explanation` | Answer keys are in the public CDN JavaScript. Each item carries its correct `category` and an `explanation`. A learner can read the answers from the chunk before a graded run. This undermines the leaderboard. | Strip answers and explanations from client material. Serve feedback only from the proctor after a submitted answer. If client-side solutions are intended, drop the graded leaderboard. Confirm intent first. |
| 3 | high | `C/🔣️.json:330-337` (`"unlocks"`: energy `0`, five topics `null`); `C/README.md:12` | `null` means "awaits scheduling", so five of six topics are locked. The README says "the configured release schedule controls access", but no release times are authored and no gate reports this. | Author Unix-ms release times per topic before go-live, or document that five topics stay locked. Make `deploy-check` list the locked topics. |
| 4 | high | `D/compose.yaml:50`, `:115-117`; `C/README.md:620-629` | All learner state is one SQLite file on one host volume. Backups are manual or an optional cron line on the same host. Nothing in the stack or bundle schedules backups, copies them off-host, or drills a restore. | Ship a systemd timer or sidecar with `docker-stack-bundle` that runs `proctor backup` daily to a path off the volume, with retention. Add restore drills and backup-age alerting to the monitor step. |
| 5 | medium | `D/compose.yaml:68-112` (caddy has no `user:`); `:101-102` (`NET_BIND_SERVICE`); `D/Caddyfile:12`; `C/README.md:540` | Caddy runs as root inside its container, which breaks the non-root requirement. The comments claim "without any capability", but `compose.yaml` adds `NET_BIND_SERVICE`. | Run `user: "65532:65532"` with `cap_add: [NET_BIND_SERVICE]`, and make `/data` and `/config` writable by that uid. Or lower `net.ipv4.ip_unprivileged_port_start`. Fix the comments to match. |
| 6 | medium | `D/compose.yaml:39`; `C/🎁️stack-bundle` `🟦️.ts:142`; `C/🧱️docker-stack/🟦️.ts:55`; `C/🐳️docker-image/🟦️.ts:34,65,78` | Mutable default tag `latest`. With `pull_policy: missing`, a host never refreshes `latest`. The proctor image is not pinned by digest in compose. | Require `PROCTOR_TAG` with no default, or default to the content-addressed `sha-…` tag. Have the bundle rewrite the proctor image to `@sha256:` in its compose, as it already does for Caddy. |
| 7 | medium | `D/compose.yaml:65-66` (`memory: 1G`, `pids: 512`); `P/🔨️modules/🎚️config/🦀️.rs:13,21` (frame 256 KiB, sockets 8192) | Worst-case buffering is about 8192 × 256 KiB = 2 GiB, above the 1 GiB limit. A slow-client flood can OOM-kill the proctor. Tokio blocking threads also count against `pids: 512`. | Measure in the capacity test (`P/🧪️tests/🏋️capacity`). Then raise `memory` or lower the socket cap and frame size, and size `pids` to the measured thread count. |
| 8 | medium | `🧰️framework/🛍️products/🖥️server/🔨️modules/📡️gateway/🔁️streams/🦀️.rs:186-187, 243-244` | WebSocket liveness: the gateway only answers a client Ping with a Pong. No server-initiated ping or idle reap was found. Dead NAT or mobile sockets hold the per-address and total socket caps. **verify** |  Send a server ping every 25-30 s, close after two missed pongs, and report the open-socket count. |
| 9 | medium | `C/README.md:741-743` (IPv6 note) | Docker's userland proxy can replace the client IPv6 address with the bridge gateway. Then all IPv6 learners share one rate-limit bucket (`PROCTOR_LIMIT_SIGNUPS_PER_HOUR`, `P/…/🦀️.rs:19`). This is left as a manual check. | Set `"userland-proxy": false` in the host `daemon.json`, or use NAT. Make the check a runbook step with an expected output. |
| 10 | medium | `C/README.md` step 3 "The Docker host, once" (~L470-500); `P/README.md:421` (clock-based windows); `C/🔣️.json:330-337` (unlock times) | No NTP or clock-sync requirement. Unlock times, leaderboard windows and run clocks all use the host clock. | Add a clock-sync check (`timedatectl show -p NTPSynchronized`, or chrony) to runbook step 3, the uptime monitor and the preflight. |
| 11 | medium | `C/🌐️site/🟦️.ts:152` (only `say("REHEARSAL …")`); `W:129-132` | `publish --configuration=release` accepts a `PROCTOR_URL` override and only logs a warning. The workflow then uploads whatever was staged, so a rehearsal artifact can reach the production Pages site. | Throw when `proctorOrigin !== COURSE_PROCTOR_ORIGIN` in release configuration. Or have the workflow assert the origin in `index.html`. |
| 12 | medium | `D/🟦️.ts:112-122` (`COURSE_SITE_HEADERS`), `:111` ("GitHub Pages ignores the file"); `W:130-132`; `C/README.md:733` | The `_headers` file is ignored by GitHub Pages, which is the production host. The public site therefore sends no HSTS, no `X-Frame-Options`, no `frame-ancestors`, no Referrer-Policy and no cache rules. The runbook table still lists `_headers` as part of the deployed site. | State the limitation in the runbook, or move production to a CDN that honours `_headers` (Cloudflare Pages, Netlify) and enforce HSTS there. |
| 13 | medium | `C/🌐️site/🟦️.ts:83` (requires `.nojekyll`); `C/README.md:465`; `W:16` ("dot files are not uploaded") | The publish gate requires `.nojekyll`, but the runbook and the workflow say Pages does not upload dot files. If that is true, Pages runs Jekyll on the site. **verify** | Inspect a real `upload-pages-artifact` output. Correct whichever claim is wrong. |
| 14 | low | `D/Caddyfile:17-19` (global options, no `email`) | Let's Encrypt expiry and revocation notices go nowhere. | Add `email {$ACME_EMAIL}` to the global block. |
| 15 | low | `D/compose.yaml:90-96` (caddy healthcheck hits the admin API `127.0.0.1:2019`) | The health check passes even when the proxy cannot reach the proctor. | Probe the proxied path, e.g. `wget -qO- --header 'X-Forwarded-Proto: https' http://proctor:8791/instance` from inside the caddy network. |
| 16 | low | `P/🔨️modules/🧩️instance/🦀️.rs` (gatekeeping, `:639-660`, no `Cache-Control` on responses) | API responses carry no `Cache-Control: no-store`. Browsers and intermediaries may cache leaderboard and course state. | Add `Cache-Control: no-store` to all `/commands`, `/queries` and `/instance` responses. |
| 17 | low | `P/🔨️modules/⌨️cli/🦀️.rs:668` ("through tini"); `D/compose.yaml:37-66` (no `init`) | The comment is wrong: there is no tini. The proctor is PID 1 and handles SIGTERM itself. It spawns no children, so no zombies. | Correct the comment, or add `init: true` for defence in depth. |
| 18 | low | `D/🟦️.ts:112-122` | `_headers` has no `Cache-Control` rule for `/assignments/*`, `/manifest.webmanifest`, `/robots.txt` or `/favicon.svg`, which are not content-hashed. There is also no `Permissions-Policy` and no HSTS. | Add rules for those paths and a `Permissions-Policy` that denies camera, microphone and geolocation. |
| 19 | low | `C/🏗️builder/🌐️vite/🟦️.ts:70-82` (`frame-src 'self'`, `object-src 'none'`); `C/📚️course/…/📝️assignments/🟦️.tsx:70` (PDF in `<iframe>`) | The PDF viewer is rendered inside an iframe under `object-src 'none'`. Whether that works in every browser is not proven. **verify** | Check the assignment PDFs in the Chromium, Firefox and WebKit e2e runs. |
| 20 | low | `C/🏗️builder/🌐️vite/🟦️.ts:73` (`style-src-attr 'unsafe-inline'`) | Permits inline style attributes. Acceptable for React, but a loosening. | Keep and document, or move to hashed or nonced styles. |
| 21 | low | `D/Caddyfile:56` (HSTS `max-age=31536000`, no `includeSubDomains`) | Acceptable. Consider `includeSubDomains` once no subdomain serves plain HTTP. | Optional. |
| 22 | low | `C/README.md:693-699` ("There is no access log") | No access logs means no abuse tracing. This is a deliberate privacy choice, but it is not recorded as a decision. | Keep, and write the decision and retention in the privacy notice. |
| 23 | low | `C/README.md:700-702` ("look at the host's disk now and then") | The volume grows without a bound (100 000 registrations ≈ 170-650 MiB). Nothing alerts on disk use. | Add disk-use alerting to the monitor step. |
| 24 | low | `C/README.md:540`, `:543`, `:459`, `:481`; `D/Caddyfile:12` | Stale and contradictory docs: "without any capability" versus `NET_BIND_SERVICE`; dated "rehearsed on 2026-10-02" and "on 2026-10-15 the repository had no runner" notes. | Update when the gaps above are fixed. Remove dated status lines from the runbook. |
| 25 | low | `C/🚀️deploy/🧱️docker-stack/🟦️.ts:55`; `🎁️stack-bundle/🟦️.ts:142` | Verify tags default to `latest`, so the stack check does not test the image that will be released. | Require an explicit `--tag` in the release path. |

## Checked and sound

- TLS is terminated by Caddy with automatic certificates, with an operator-supplied `.pem` path as an alternative. Plain HTTP redirects. HSTS is sent on the API (`D/Caddyfile:56`).
- Request body limit is enforced twice: Caddy 413 (`D/Caddyfile:48-52`) and the proctor's `PROCTOR_LIMIT_BODY_BYTES`.
- Forwarding is trusted only from Caddy. Caddy replaces `X-Forwarded-Proto` and the proctor reads the last `X-Forwarded-For` entry (`P/🔨️modules/🎚️config/🦀️.rs:32-33`). Production refuses to boot without an allowlist and `PROCTOR_TRUSTED_FORWARDING=proxy` (`🎚️config/🦀️.rs:261-269`).
- CORS grants only `https://architektur-und-technologie.de`, which matches the site host exactly.
- Proctor image: distroless, digest-pinned base, UID 65532, read-only root, `cap_drop: ALL`, `no-new-privileges`, no published ports, `stop_grace_period: 30s`, SIGTERM handled, WAL folded on shutdown (`P/🔨️modules/🧩️instance/🦀️.rs:597-620`). SQLite runs in WAL with `synchronous=FULL`, and the remakeable-rows exception is documented.
- Restart policy, json-file log rotation (10 MB × 5 per service), and CPU and memory limits are set on both services.
- No secrets in the repo or the compose stack. GHCR is pushed with `GITHUB_TOKEN`, and every action is pinned to a commit.
- Routing: hash-based, so `404.html` gives correct deep-link behaviour.
- The CSP on the site (`C/🏗️builder/🌐️vite/🟦️.ts:70-82`) allows connections to the proctor origin only and hashes the inline boot script. No external resources were found loaded by the site.

## Method and limits

- Read: all files in `D/`, `W`, `C/🏗️builder/🌐️vite/🟦️.ts`, `C/📚️course/🟦️.ts`, `P/🔨️modules/🎚️config`, storage, instance, CLI, and the runbook in `C/README.md`.
- Not done: no container build or run, no `caddy validate`, no browser test of the CSP, no check of the framework's WebSocket code beyond the cited lines. Items marked **verify** are the open ones.

## Fixed (deploy-configuration slice)

Verification limits: no Docker daemon and no working Cargo ingress (`stale-binary-contract`) on this machine, so the Rust tests below and `docker-stack-check` were written but not run. The TypeScript deploy suite (`vitest ... deploy`) is green except two failures that predate this slice and concern the new `ai-llm` assignment PDFs (`assignmentFiles` fixture caps at 6, artifact fixtures lack them).

| # | Verdict | What was done |
|---|---|---|
| 1 | fixed | `courseLegalProblems` (schema `$defs.PublicLegal`); `publish` and the `deploy-check` drift step throw, the warning is gone; `🔣️.json` `legal` untouched (human supplies URLs); build unaffected. |
| 2 | confirmed, not adjudicated by this slice | Answer keys ship in the client; left for the human (confirm intent first). |
| 3 | left for the human | Release times for five topics are authored content. |
| 4 | fixed | `proctor backup-schedule` verb (Rust, with unit tests), compose `backup` service (6 h, keep 28, `PROCTOR_BACKUP_DIR` may be a host path or mounted off-host disk), `volumes-owner` one-shot, stack check waits for a verified copy, bundle README and runbook. Copying off the host remains an operator step (documented one-liner). |
| 5 | fixed | Caddy runs as 65532 with `net.ipv4.ip_unprivileged_port_start=0` and no capability; one-shot chown of its volumes; comments and cert-permission docs corrected; drift check forbids a Caddy capability; stack check asserts the user. |
| 6 | fixed | `PROCTOR_TAG` required (no default), bundle pins the content-addressed `sha-<commit>-<image id>` tag (refuses dirty builds). A registry `@sha256:` pin is not possible for a locally loaded image; the content-addressed tag is equivalent. |
| 7 | partly refuted, fixed | The 2 GiB figure is a bound no flow reaches (frames are produced per tick and capped by the 16 MiB/s presence budget); memory raised to 2G, derived and asserted in a test. `pids` unchanged. |
| 8 | partly refuted, fixed | Presence socket (the one the course uses) already pings every 20 s and reaps at 60 s idle. The durable event-stream and document sockets had neither: added `STREAM_KEEPALIVE`/`STREAM_IDLE`, `pump_events_every`, `drain_until_idle` and Rust tests (not run, see above). |
| 9 | documented | Cannot be fixed in compose; runbook and bundle README carry `"userland-proxy": false` and the `curl -6` check. |
| 10 | fixed | Runbook and bundle README require `NTPSynchronized=yes`; drift check requires the runbook to name it; stack check fails on more than 5 s skew. |
| 11 | fixed | `requireProductionProctor` throws in `publish`. |
| 12 | fixed | Referrer policy moved into the sealed document (`meta`, builder plus `siteDocumentProblems`); `_headers` gained Permissions-Policy, HSTS and cache rules; runbook states GitHub Pages ignores it and that HSTS comes from Enforce HTTPS. `frame-ancestors` cannot be set on GitHub Pages. |
| 13 | refuted | Actions-deployed Pages never runs Jekyll; `.nojekyll` is harmless either way. Docs and workflow comment corrected; the publish check still requires the marker. |
| 14 | left | An empty `email` placeholder is invalid Caddy syntax; the owner may add a literal address to the Caddyfile. |
| 15 | fixed | Caddy healthcheck also asks the proctor through the compose network. |
| 16 | fixed | `Cache-Control: no-store` on every proxied response (Caddyfile, asserted in tests and the stack check). |
| 17 | fixed | tini comment corrected. |
| 18 | fixed | `_headers` cache rules and Permissions-Policy added. |
| 19, 20, 21, 22, 23 | left | Verify-in-browser, accepted loosening, optional, privacy decision, monitoring advice; runbook now mentions the disk and clock check. |
| 24 | fixed | Stale dated runbook lines and capability comments removed. |
| 25 | refuted | The default `latest` is only the local build reference; the checks run on that image id and publish aborts if the id changes. |

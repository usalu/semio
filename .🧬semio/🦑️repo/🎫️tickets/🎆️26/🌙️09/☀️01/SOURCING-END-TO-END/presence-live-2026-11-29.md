# Presence live (2026-11-29): journey written, NOT run

## Result
No live verification happened: no hub, serve or browser was started. Both build routes were blocked by host contention for about 2 hours, so there is no en/de pass or fail and no product bug found or fixed. Nothing is claimed green.

## Blockers observed
- `repo capacity run --memory=4096 -- repo run os-hub:build-dev`: queued about 25 min behind peers (4608/4500/3072 MB commands), then stuck over 11 min in "Reading the project graph slice" because the graph service was replaced repeatedly by peer edits ("follow 23 of 64"). I stopped it (my PIDs only).
- `repo capacity run -- repo ./📜️script.ts local-hub-owner ...` fails with "Original parent Script process invocation required" (the `repo ./script.ts` door does not issue an invocation when nested under `repo capacity run`).
- `repo capacity run --memory=4096 --cpu=2 -- repo run os-hub:local-hub-owner -- http://127.0.0.1:8789 --packages stdio,gis,sourcing,space`: admitted, then the graph read stalled under host swapping, and the graph service finally refused startup ("runs without a capacity grant and the host cannot carry it"). The hub was never built or started.
- I did not try the native cargo fallback. It would only build `os-hub`; `local-hub-owner` also needs the trusted catalog bundle, session broker and profile wiring from `🌎️hub/🚀️local-bootstrap/👷️dev-owner/🟦️.ts`, which I did not replicate.
- No process of mine is left running. Port 6081 untouched. No source file changed.

## Written (in `$T`, untested)
- `journey-collaboration.ts`: the old `SOURCING_RELAY_URL` block (never run, assumed a bespoke relay host the hub bypasses) is replaced by `hubSteps(browser, language)`, enabled by `SOURCING_HUB_SERVE_URL` (`SOURCING_HUB_ONLY=1` skips the 6081 local-only steps; `SOURCING_RELAY_CONTROL` adds the cut step). Steps, each in en and de:
  - user1 and user2 sign in through the shell hub form (`[data-semio-hub-sign-in]`, harness constants);
  - user1 creates and shares a space, creates a sourcing curation document, user2 opens the same one;
  - roster shows the other user (role, localized label, distinct ids);
  - hover and selection marks on Pool rows, in the Grid (`peer-selection`), both directions;
  - curation edits both ways, with convergence of both Curated tables;
  - a 5 s link cut: frame latency under 2 s, an edit typed during the cut reaches the peer, roster returns, no "fresh authoritative restore" notice;
  - user1 leaves, so user2's roster and marks clear.
- `presence-live-relay.ts`: the dev-collaboration harness relay (`collabStartLinkRelay`) with a loopback control port (`/cut/<ms>`).
- `presence-live-users.ts`: provisions user1/user2 with `os-hub credential set` into the hub data root read from the owner log (needs `S_OS_HUB_BIN`).
- `presence-live.sh`: orchestrates hub owner (8789), users, relay (8791), official serve script `serve sourcing react prototype` on 6084 with `S_HUB_URL` = relay, then the journey per language. It still needs a way to set `S_OS_HUB_BIN` (hub binary path) before the users step, and the selectors in `hubSteps` (kind picker option for sourcing, `[data-peer-marks]`, roster text containing display names) are assumptions from the existing harness that the first run will confirm or correct.

## Open items
- Run `presence-live.sh` when the host has about 6 GB free and the graph service answers; fix what the first run shows.
- Unverified assumption: the browser dev-session broker (`/_semio/dev/local-session`) may sign both contexts in as the same dev identity before the form; if the sign-in button is absent, the "two different users" premise needs the serve started without the broker.
- Wasm: not needed by anything I changed (no product code touched).

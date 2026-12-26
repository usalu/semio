# CAD Pages Release Audit

## Release path

The Pages destination is `/Users/ueli/Documents/cad.semio-tech.com`. Its checkout was clean at `⛳wip...origin/⛳wip` on 2026-12-26. No files in that checkout were changed.

The established publisher is `production/publish-site.sh`. Its `all` action builds the bundle, assembles it, validates the stage with `check-site.py`, then publishes it. Defaults are `SITE_STAGE=$HOME/.sbc/site`, `SITE_SESSION=$HOME/.sbc/site-session`, and `SITE_TARGET=$HOME/Documents/cad.semio-tech.com`. It sets `SITE_WITHOUT=graph,spatial-session` by default. It writes the destination checkout, so run only after smoke and diff review.

The repo graph query still fails because its sealed Rust partition is missing on this host. Blocker `g1-m16-898` was reported. This prevents target lookup through `repo show projects` but does not prevent using the ticket's established release script. A fleet snapshot showed 8 free workers, all currently free-listed hosts were macOS. No free Windows or Linux worker was verified.

## v19.1 candidate and destination comparison

The latest `production/status.md` handover identifies `/Users/ueli/.sbc/site-v191b` as the v19.1 candidate, served at port 8817. It records that candidate's smoke, restart, buttons and theme checks passed. It also documents an intermittent duplicate/layer trap at large object counts and a restart-after-trap path where a command is not applied and no user-facing notice appears. The handover says v19.1 can be published.

The complete destination root is not byte-for-byte identical to the candidate root. Direct SHA-256 comparison confirmed that `index.html` is identical (hash prefix `b2c7bd4ceb8ff94c`) and every file in `r/b62e9e71c9b6` is identical: 1,120 files, none missing, extra or changed. The deployed root has 1,193 additional files beyond the candidate, including the packed manifest and unpacked runtime/module directories. The current versioned release payload matches v191b exactly while root packaging differs.

## Candidate smoke command

`production/accept.mjs` runs each release check in a fresh browser profile and returns nonzero on any bad verdict. The ticket records the v191b server at port 8817. For the editor smoke against that candidate:

```sh
ONLY=smoke node ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/production/accept.mjs" http://127.0.0.1:8817/
```

For all release acceptance cases against the same candidate, omit `ONLY=smoke`. If port 8817 is no longer serving `/Users/ueli/.sbc/site-v191b`, first start a plain static server rooted at that directory on 8817. This audit did not execute browser tests.

## Next release steps

1. Run the exact-candidate smoke above against the known v191b server, or serve `/Users/ueli/.sbc/site-v191b` at port 8817 if needed.
2. If a new site build is needed, use the existing `production/publish-site.sh all` flow with its default stage and Pages target after recording the current Pages diff. Do not copy module folders by hand.
3. Inspect the staged tree with `production/check-site.py` and run the acceptance smoke against that exact staged output served by a static server before publishing.
4. After publication, compare `index.html` and the complete `r/<release>/` file map and hashes against the candidate. Verify the Pages checkout with `repo tools exec git -- -C /Users/ueli/Documents/cad.semio-tech.com status --short --branch` and inspect the complete diff before handoff.

The known large-object intermittent trap and silent command loss after automatic restart remain in the release status. No candidate smoke was run in this read-only audit.

# Energy Pages acceptance portability audit

The eight first-visit and reload checks now wait for a visible 3D canvas, nonempty example geometry, a finite camera and an unchanged camera and geometry revision over 750 ms. They record settled frame latency and reject refused HTTP responses, retaining the eight-view camera comparison and screenshots. This removes eight unconditional nine-second sleeps from the gate. The neutral frame fixture passed all five cases via JSDOM and the independent Three.js camera-distance oracle (`20261228T034659229Z-63719-lwidrk`). A complete browser replay on the proposed release is still outstanding.

A combined run passed 62 tests and 360 assertions across the static exporter, shell weather binding, first-visit frame, release gates, and fleet observation (`20261228T035743417Z-93103-3h3er0`). Chromium, Firefox, and WebKit executable paths from the managed Playwright loader are all present and executable (`20261228T035905147Z-96887-nqlitu`).

Read-only source review, 2026-12-28. No release build, browser run, source change or deployment was performed.

## Proven acceptance entrypoint defect

The former `site/accept-on.sh` located Bun exclusively under `$HOME/Library/Caches/semio/runtimes/bun/*/bun`. A normal Linux or devcontainer home without that tree yielded an empty executable argument. Native Windows required a separately installed POSIX shell and Unix utilities. The repo tool registry already provides the pinned Bun executable on each supported platform.

The former wrapper returned the final suite's status even when the first-visit check failed. A successful second check could therefore conceal a failed first visit.

The older [site/source.sh](site/source.sh) also assumes `$HOME/.frz/site-1223e/src`, POSIX shell utilities, `rsync`, `patch`, and macOS `cp -Rc`; it is a machine-specific prototype source recipe, so this alone does not establish a defect in the current owned release target.

## Scope and limits

The Play [check entry](../../../../../../../../🏢️semio-tech/🎡️play/🔨️modules/🌐️static-site/📜️script.ts) serves a validated directory and spawns the supplied command. The wrapper's Play script and the browser startup modules exist in this checkout. The inspected absolute paths are shorter than 256 UTF-16 code units on this machine.

## Acceptance launcher repair

[site/accept-on.ts](site/accept-on.ts) replaces the shell wrapper. It uses the repo-provisioned Bun executable, passes paths and selectors as process arguments, holds one managed capacity grant across the browser checks, and verifies the candidate's static site files before starting.

```text
repo capacity run --memory=1536 -- repo tools exec --light bun -- <ticket>/site/accept-on.ts <exported-folder> [scenario-selector ...]
```

The real CLI refused a folder without the release artifacts in `20261228T022903386Z-47818-4k6e53`.

[Full release invocation](site/accept-on.ts) runs first visit and feature acceptance, requires portable weather and central-air evidence, then checks startup on Chromium, Firefox, and WebKit, English and German axe, same-tab IDF reopen, offline edit/reload, and Pages download cancellation and resume. Each selected browser must be installed, expose the required capabilities and mount the actual candidate. A separate discovery invocation can exercise the translated unsupported-browser notice and confirm no engine fetch takes place. Run `acceptance/startup-recovery.ts` for explicitly simulated capability loss and transient startup failures. The neutral matrix routing cases passed with the independent Ajv schema in `20261229T181818638Z-62153-wckx94`. An invocation with scenario selectors keeps the focused path, where `FIRST_VISIT=no` is available. The full invocation always runs first visit. The next check starts only after the current check succeeds, and each browser script identifies itself in the log.

The six neutral gate cases passed with the independent XState oracle on macOS in `20261228T024559934Z-93480-9qsczu`, after reproducing failure against the two-gate runner in `20261228T024527431Z-92142-0y4ejs`. The cancellation fixture uses a partial response capped by the actual engine size and waits for observable progress before cancellation. Full browser execution on the optimized candidate and cross-platform execution remain to be verified.

After all checks pass, the full gate writes `release-acceptance.json` in its own report folder under `🗑️generated` and prints the path. Separate report folders keep concurrent candidate runs from overwriting one another. The receipt contains the exact entrypoint, manifest and worker SHA-256 digests. The manifest identifies the immutable trees and the static checker verifies those trees again before staging. Pass the full acceptance receipt and the separate predecessor-to-candidate open-tab upgrade receipt after the interface root and before the component descriptor paths. [Staging smoke evidence](site/stage-smoke.md)
The full acceptance receipt is version 4. It requires the nine declared core startup, example, edit and annual-run timing observations. The combined targeted suite passed 19 tests and 324 assertions in `20261229T183550650Z-96975-pkbhsm`. The current managed Playwright loader returned executable files for Chromium, Firefox and WebKit in `20261229T183612272Z-97848-zoxlqc`. This check established path availability. Engine launch, capabilities and measured latency still require the optimized candidate and a real browser run.


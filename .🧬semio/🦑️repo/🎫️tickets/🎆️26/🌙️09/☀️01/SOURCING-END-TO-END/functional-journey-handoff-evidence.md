# Functional Journey Handoff

`functional-journey-handoff.py` waits for the exact `sourcing-dev-after-contained-retry-2026-12-05-0140` dev PID and observes its uniquely identified browser observer before accepting its receipt. It validates separate PID-relative HTTP and browser timestamps, loopback origin, four activated plugin digests, both exact startup panel outcomes, and the matching target dev log. It stops on ambiguous observers, stale or invalid evidence, process exit, or a six-hour wait limit. A unique generated output directory prevents a duplicate launch. The existing runner receives the authenticated origin, isolated output, and English and German; its maximum duration is three hours. The dev server is left running.

Preflight passed: two no-browser tests for valid and invalid receipts and freshness; the exact existing runner Bun executable selection also resolved an executable. Native `sh` is available; `repo tools exec --light sh` is not registered, so the existing shell runner uses the native shell while its own work uses repo capacity. Receipt fields and expected panel names were checked against `check-sourcing-dev-browser.ts`. Details: `🗑️generated/functional-journey-handoff-preflight.log`.

The watcher has not been started. It must start before the target browser observer finishes, and the operator should redirect its output to a new log under `🗑️generated`.

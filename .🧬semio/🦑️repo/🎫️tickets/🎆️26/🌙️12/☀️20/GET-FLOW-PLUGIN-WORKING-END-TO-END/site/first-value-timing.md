# First-visit navigation to observed value

The full bilingual candidate acceptance now adds `firstVisitNavigationToValueMs` to the first-visit case. The existing assertion polls the actual node text for the same evaluated primitive value. Each poll reads text and immediately samples the current page’s navigation entry and monotonic clock in the same browser execution; only the poll whose text satisfies the existing value predicate contributes a sample. The observation is `performance.now() - navigation.startTime`, not a sum of graph-ready and commit durations. If that successful observation has no valid navigation or clock sample, the value is null and `firstVisitNavigationToValueUnavailable` explains why. Existing graph-ready and Enter-to-value fields, assertions, receipt binding and acceptance conditions are preserved.

The result includes real automated insertion, editing, application work, and polling delay from navigation to the first *observed* matching value. It is not engine-only execution time or the exact instant of the internal computation, nor an enforced speed budget. A fresh browser context does not guarantee cold OS/disk or browser-process caches. A failed assertion does not publish a successful value observation. The candidate command remains the full `flow-acceptance.ts --candidate=<published-folder> --browser-channel=chrome` gate.

The neutral fixture includes zero, fractional, missing, reversed and negative samples; SQLite independently computes the same arithmetic and the test checks nonfinite inputs. Initial red run `20261229T183928408Z-73424-2z2hse`; final focused run `20261229T184001418Z-76912-lq6z07`: 1 test, 16 assertions passed. Parse-only Bun transpiler run `20261229T184017189Z-78736-42keze` passed.

The attempted `--dry-run` (`20261229T184006503Z-77463-8qeynu`) unexpectedly attempted to launch bundled Chromium; the executable was absent and no browser started. It was not a passing acceptance test. No candidate browser run or build was performed. No product file was changed.

SHA-256:

- `flow-acceptance.ts`: `880e060c069b27405bfef4bf20a177faea7a8fe69fb6149171a2b877dca371a5`
- `site/first-value-timing.ts`: `8f700d53bf24cfc735a16f7b8757d40754075a6fb432959f114c452385bac8bf`
- `site/first-value-timing.json`: `d7e0a3184f50fb7a6c4f86e6efc00658174acbfdbe10ba6199270926bf15c2b4`
- `site/first-value-timing.test.ts`: `3b91829f1b8d1e76174294349e23790dabae191ca6ed529304a6a9fbb4e3d6d6`

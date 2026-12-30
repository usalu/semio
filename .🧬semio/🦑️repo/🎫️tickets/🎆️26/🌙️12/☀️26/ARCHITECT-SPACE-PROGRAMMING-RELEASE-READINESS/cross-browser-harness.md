# Cross-browser acceptance harness

Both Pages workbench and large Checks harnesses share SEMIO_PLAYWRIGHT_ENGINE, accepting chromium, webkit, or firefox. An unset value retains the previous Chromium behavior, including the macOS installed Chrome fallback when Playwright Chromium is absent. An explicit selection requires its Playwright-managed executable and refuses before launch if absent; an invalid value is refused and no engine substitution occurs.

The production verifier imports both harnesses in one process. The static-site staged verifier receives scriptInvocationEnvironment(child, process.env), which preserves the caller environment, and the publisher's post-check also inherits its environment. A future invocation can set SEMIO_PLAYWRIGHT_ENGINE=webkit or firefox on the publisher or direct verifier. An already-running publisher retains its existing process environment.

The language-neutral fixture is validated with Ajv. The scoped Bun test passed 2 tests and 13 assertions, including an actual absent managed browser rejection. No browser was installed or launched, and no cross-browser acceptance verdict is claimed.

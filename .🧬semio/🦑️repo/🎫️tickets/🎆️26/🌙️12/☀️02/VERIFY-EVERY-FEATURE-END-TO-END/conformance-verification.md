# Repo conformance driver capture

The canonical semio plan-closure scenario failed before any scenario ran. The sealed command's computed import resolved the registered semio driver, but its source snapshot had no authorization for that target. The authorizer schema recorded one computed import for the conformance command with an empty root list.

The new source-capture regression reproduced the missing mapping for a registered driver. The schema now captures the exact semio, Nx, and Bazel driver paths on that import site. The focused regression passed with one test and four assertions. It derives the expected paths from the canonical backend registry, resolves their names using the platform URL APIs, and checks the sealed import table for each driver.

The first full closure-law run found four further computed sites outside its declarations. The service-end path now captures its two known warden modules through literal imports, Doctor declares its six exact optional targets, and the repository browser helper captures the installed Playwright module through a literal import. The two selected closure checks passed after those changes.

The `test-file` router now uses the installed Vite native config loader to load the chosen product configuration. This preserves project root and test mode and keeps arbitrary product source outside the sealed command's computed import mechanism. A focused test loaded the actual OS worker Vitest configuration and verified root, environment, and suite coverage.

The canonical semio plan-closure scenario completed after the source promotion. The real invocation reported one satisfied, zero failed, and zero unobserved, which verifies that the sealed command can load and execute the driver. The full source-closure suite subsequently passed all five tests and 137 assertions. The three-backend conformance suite is running. The graph slice worker transport has a separate [verification report](slice-worker-verification.md).

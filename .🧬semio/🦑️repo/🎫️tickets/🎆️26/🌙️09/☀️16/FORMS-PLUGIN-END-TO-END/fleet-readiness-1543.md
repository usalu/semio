# Fleet diagnostic readiness at 15:43 UTC

repo fleet status --section hosts showed m01 and m12 physically free. Worker records show m01 readiness 300 hours old with 13 unapplied replica events, and m12 176.8 hours old after native-stage failure. Neither is confirmed eligible.

Worker status separately showed 10 ready but degraded workers; m14 reported 7923 MB free and 36.63 GiB disk with a fresh machine sample, while host status marked it busy/no-headroom and lock screen. It is only a potential candidate, not a confirmed signed test-file target. repo fleet why-not-ready returned that the fleet store could not be read, exit 2. Conditional on later verified readiness, compare signed current test, mount and dependencies against live WIP before interpreting any remote result. No dispatch or local owner change occurred.

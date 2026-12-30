# Shell journey boot wait

The shell lifecycle's primary-session establishment catch logs `Framework OS boot failed`, records the failure and returns `failed` (`📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/🚀️plugin-lifecycle/🧱️lifecycle-state-and-install/🟦️.ts:277–285`). The ticket shell journey records console errors but previously waited 180 seconds for the ready marker before inspecting them.

Ticket `📜️boot-wait.mjs` now polls the existing ready locator in 500 ms slices and terminates on that exact error-level terminal boot signal, retaining the recorded message in the thrown error. Other console errors do not trigger this early path; unrelated Playwright errors propagate, and the original 180-second ceiling remains. A console offset before each navigation or reload prevents an older boot failure contaminating a later attempt. Existing session assignment and outer journey cleanup are unchanged. The two-second post-ready delay remains.

`🧪️boot-wait-test.mjs` independently supplies a clock and fake wait and checks successful readiness, early terminal error with details, ignored old and ordinary errors, and timeout. Both Node syntax checks and the fixture passed through the repository's light tool route at 09:06 UTC. Browser verification still needs to exercise the exact release under its digest gate.

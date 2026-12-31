# Why the native law of `repo land` ended with 137 under the fence (31 December 2026)

Proof: probe `land-command-trace-CHECK-ONLY-stage` (ninth case alone, prints every file change before it happens). Its last line before the kill:

`mkdirSync ~/Library/Caches/semio/agent-sessions/192a09b16def/d.lock`

Chain: `🚉️land/🧭️flow/🟦️.ts:121` -> `🚉️land/🛎️claims/🟦️.ts:14` -> `🏃️process/🪪️agent-sessions/🌿️current/🟦️.ts:46` -> `🪪️agent-sessions/🗄️store/🟦️.ts:64`.

Fault: the test. The registry is per user and placed by the environment the program is given; the claim port's `agent` replaces the lookup, and the ninth case did not pass it. Live's claim code does the same.

Mend: `land-command-test-keeps-to-itself-stage`, sum `0a467b9d0338750cf7ef706bf9384c411ee57e7eb5b57966380a2872db386b07`; against `gate-mended-landing-5-land-command-stage` one line of `🧪️tests/🧬️native/🟦️.ts`: `claims:{directories:<scratch>/claims, agent:"T1"}`.

Run: job `land-command-test-keeps-to-itself-joint-CHECK-ONLY-stage-f5eef26b-1798737246764`, exit 0.

The second probe was withdrawn unrun and is not needed. The probe stages `land-command-trace-CHECK-ONLY-stage` and `land-command-trace-2-CHECK-ONLY-stage` are never to land.

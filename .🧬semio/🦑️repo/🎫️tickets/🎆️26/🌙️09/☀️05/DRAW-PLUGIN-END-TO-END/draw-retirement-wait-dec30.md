# Document open retirement wait

The native and kept-document open paths wait for outstanding program retirement to settle before accessing the same owner. The prior 64-round limit did not bound an individual unresolved retirement, so an open and its Cancel action could remain stuck indefinitely; exhausting the round count could also return while retirements were still active.

The wait now refuses to proceed after 30 seconds or task cancellation, releases its timer and abort listener, and continues to wait for retirements added during a successful wait. Transfer and kept-file tasks pass their actual cancellation signal. The existing failure/cancellation paths release the transfer and report opening failed or cancelled. A retirement itself is not cancelled or declared complete.

The language-neutral interruption cases and independent SQLite expectation exercise timeout and cancellation. The initial focused test was red (20261230T043050534Z-81073-wlxe8j); its new options API was not yet present, so the old numeric second parameter caused an immediate return rather than reproducing the default-argument hang. The completed focused and adjacent suite passed 11/11 (20261230T043148231Z-21821-jj0615), including a late-added retirement and timer cleanup. This is a focused integration seam, not a native packaged-app or mounted browser run.

## Picked-file cancellation follow-up

The picked-file path previously waited before creating its tracked operation, even when the picker returned no file. With an outstanding retirement this delayed a dismissed picker, and a selected file showed no tracked Cancel action while waiting. The wait now runs in the routed phase after task creation, receives that task's signal, and is skipped when selection is dismissed. Timeout uses the existing visible open-failed notification; a cancelled task uses open-cancelled and releases the transfer slot. The wait remains conservative across all in-flight retirements, including unrelated ones, and refuses after the shared 30-second budget rather than opening against a potentially retiring owner.

A neutral source-wiring oracle was red before the change (20261230T043405046Z-21693-gl7krk). The source check, actual picked-file flow cancellation test, and bounded-wait cases passed 23/23 (20261230T043436836Z-45595-8k33ie). The actual flow test uses a controlled retirement promise; it is not a packaged native or mounted UI run. Source inspection also confirmed the earlier unload failure filter and kept/transfer signal wiring remain present.

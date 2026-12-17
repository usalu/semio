# Sourcing command stall investigation — 16 December

The editing baseline screenshot shows the `Note Shell Command` stall banner, but the same run experienced a Vite full reload at 01:07:50 after editing began. The banner first appeared at 01:09:11. Treat this observation as HMR-contaminated pending a clean reproduction; the banner establishes a ten-second threshold, not an indefinite deadlock.

The shell journal builds and dispatches the note action through the serialized input funnel. In `PluginRuntime/handle-turn-drive`, the stall watch starts inside the actor command-ingress lane after admission and wraps command page submission, guest continuations, patch acceptance, acknowledged-turn settlement, and reserved tool-spawn commitment. It ends before routing host effects and before the outer program dispatcher applies host effects or waits for operation settlement. Therefore the banner alone cannot attribute the hold to the later host refresh. Continuations also drain ingress-boundary work before submitting the next turn, so their exact stage still requires evidence.

The stall watch logs the current stage with `[os-shell] command stalled:`. Capture the full warning in a clean browser run: it distinguishes page offering, continuation status and acknowledgement count, or acknowledged-turn settlement. Then correlate that with guest and worker timings before changing queue or refresh behavior. The browser agent is collecting a clean reproduction; no product change has been made from this provisional observation.

## Clean reproduction

The full editing rerun reproduced the banner without HMR (clean `editing-en-7.png` shows 22 seconds). An isolated Grid marquee passed, so the full sequence is necessary to reproduce the observed behavior. The exact warning stage and guest evidence remain pending. Window activation is one of the shell commands journaled by `noteShellCommand`; the displayed action label alone does not identify which underlying shell event triggered this instance.

## Captured stage

A clean first-eight editing run reproduced the failure. The first six steps passed; the Curated-row click then left the earlier selection in place. The captured warning reports `continuation 593/16 (guest status more-work, ingress command-pending, 0 acknowledgements pending)` for `sourcing#1` and `noteShellCommand`. This locates the hold in the command ingress continuation, before outer effects and refresh; the reported zero acknowledgements are at the displayed stage, not proof of every prior turn.

The host deliberately keeps draining a guest that says `more-work` even beyond the nominal ceiling, because valid long operations can make internal progress without visible output. The host backs off quiet continuations after 15 seconds. A simple hard ceiling would break that existing contract; distinguish an actual guest cycle from legitimate work before changing it. The guest investigation is in `note-shell-command-guest-dec16.md`.

# Visible Process timeline and tutorial evidence

The V10 Responsive, Locale, and Tutorial reports each opened a workpiece canvas but timed out at the initial timeline assertion. Their JavaScript read visible document text without opening Actions. The successful Panels and History scenarios opened Actions before the same read. Tutorial later showed the four authored Process steps in the Artifact rows while the timeline read still failed. The Rust workpiece projects the summary from the active snapshot into the `process3d-status` engagement surface.

The three scenarios now explicitly reveal the Actions pane before reading the timeline. Responsive still requires the viewport dimensions, visible canvas, four resolved steps, and unchanged volume. Locale still requires the translated label, unchanged volume, and German sun labels. Tutorial repeats the pane setup after returning from Viewer to Editor. The helper keeps pane visibility separate from selecting the Command panel.

The tutorial fixture now ties each recording download to its own stop click and checks the expected recorded action. The prior fixture could accept a download made before the action it was trying to prove. There is no general visible recorder-armed status in this scenario, so the recorded action is the direct evidence that the start succeeded.

All nine fixture probes reproduced the closed-pane failure and passed after the repair. The Viewer tutorial receipt suite passed all six cases. The full V11 fixture preflight completed with 30 scenarios, 1,182 steps, and 50 staged assets, including both History modes. It does not execute browser scenarios.

Separately, V10 Firefox ended before the heavy phase. Its outer post-light check exhausted three 20-second deadlines while verifying the served Process core WASM. The artifact verifier did not report a digest mismatch. None of the heavy scenarios or World chains ran. The full V11 browser suite remains required.

The V11 source request was promoted through the repo scheduler after its 1 GB reservation repeatedly waited behind a 4 GB dev request. Both jobs remain active and obey the memory admission policy.

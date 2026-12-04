# Dashboard List Filtering

## Workflow

The human workflow audit exercised task start and output, task cancellation, fleet overview and readiness detail, temporary store loss, localized keyboard controls, and key customization through the standalone dashboard executable. The pre-change task overview sent typing to the launcher. Fleet offered sort and zoom controls without a way to narrow rows, and returning from a worker’s detail reset its selection. The baseline terminal law reproduced the missing task filter.

The default `Ctrl+B i` action opens the filter in either list. The effective binding appears in the keyboard help and the pane’s context menu and footer. The shared input widget supports caret movement and bracketed paste. Enter applies the filter and moves to the result list. Escape cancels the draft or clears the applied filter. Matching uses all search words and Unicode lowercase conversion. Tasks can be found by displayed name and status or their exact session identifier. Fleet matches origin, readiness, or platform, preserves whole-fleet totals and watches the same source while filtering. Returning from a worker’s detail restores its selection and filter through the next matching overview snapshot.

The filter is local to the pane. Key customization continues to use the established preference events. Status words remain visible alongside color and markers. Tasks report lifecycle and exit state in the overview and individual build-stage progress in task output. Fleet has one active watched detail per dashboard view, so simultaneous comparison of two origin charts remains unavailable.

## Verification

On macOS ARM64, 42 standalone pseudo-terminal journeys passed. The focused case drove the remapped binding in both languages and used `portable-pty` and `vt100` to observe two real running tasks and 65 real fixture origin rows. The selected task exited under the daemon’s exact session identifier and the other stayed running. The fleet filter preserved the full total, opened the same worker twice, reported a missing store and recovered its filtered current view. All 116 native terminal laws passed with one existing live-store ignore. Ajv validated the language-neutral journey with 33 assertions. The production dashboard also cross-checked for Windows GNU. No Windows pseudo-terminal run was made.

## Latency

The 65-origin macOS run recorded task-filter interaction at 321 ms in English and 310 ms in German, and fleet-filter interaction at 322 ms and 391 ms. These measurements include typing the search. First render was 53 ms and 50 ms, the first supervised task output arrived after 91 ms and 178 ms, and stopping the selected task from the overview took 163 ms and 215 ms to reach the exited state. Live fleet results appeared in 121 ms and 133 ms. The two worker-detail readings took 373 ms and 434 ms with filter typing included. The store-loss indicators appeared after 1,008 ms and 958 ms.

## Platform Coverage

The Linux ARM64 musl dashboard and standalone journey binaries cross-built successfully and ran in an isolated Linux kernel with 1,536 MiB guest memory. The enrolled host gate admitted the retry after the first request reached its admission deadline. The virtualizer exited successfully and the guest emitted `SEMIO_LINUX_DASHBOARD_HUMAN_PASS`. The focused two-task, 65-origin bilingual journey passed in 10.32 s. First render was 41–43 ms, task filtering took 269–286 ms, and fleet filtering took 332–356 ms including typing. The selected task exited after 207–219 ms and live fleet rows appeared after 118–120 ms. The Windows GNU production cross-check was repeated against the final source and passed in 7.34 s.

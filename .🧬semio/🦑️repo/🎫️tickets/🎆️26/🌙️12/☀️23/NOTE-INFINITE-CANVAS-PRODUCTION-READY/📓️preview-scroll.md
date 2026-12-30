# Read-only widget preview scrolling

Scrollable projected boxes with a region become named, keyboard-focusable native scroll regions only when read-only and vertically overflowing. Arrow keys move within bounds; wheel and pointer input stay with the scroll region, touch panning is enabled, and author drag/keyboard reorder remains on its original path. Stack wrappers retain their transparent pointer behavior. The shared observer and key handler are factored into ink-scroll and used by existing text/table views.

The red mounted test was 20261228T060319742Z-53481-96qlhc; final green was 20261228T060644925Z-71311-3cefv7 (four mounted cases, including author reorder and transparent stack). The independent AJV/SQLite fixture passed 20261228T060519763Z-64019-ts02q5. The existing table scroll case passed 20261228T060606375Z-68090-95h2ds, and repo limits found no paths near limits.

The no-region box branch remains separate: it uses the existing touch observer and wheel isolation but does not expose a focusable read-only region. Inside a transparent stack without any descendant region it also remains pointer-transparent by design. Exposing it requires an accessible authored label and a deliberate stack hit-testing contract; it was not silently changed here. No real-browser or release build was run.

## Regionless producer boxes and browser probe

The previous no-region boundary is now addressed for read-only scroll boxes. Overflow exposes a named region with a localized English/German fallback; author boxes do not acquire that scroll focus. A stack recognizes read-only scroll descendants while keeping non-overflowing decoration pointer-transparent. The mounted fixture includes the real Poll producer structure (question field, regionless options, option row controls and progress, new field) and verifies no read-only mutation. Red was 20261228T061019888Z-90633-3xf6q4; the combined eight-case mounted suite passed 20261228T061529798Z-18872-ksltqw. Regionless neutral policy passed AJV/SQLite in 20261228T061304633Z-5689-9xu8kj; limits are clean.

The separate source-backed Chromium probe is `🧪️widget-scroll-browser.mjs`, with its own HTML and TSX entry. Its admitted request 20261228T060916344Z-85465-hyhpf4 waited for capacity and was cancelled on request before browser launch (exit 130). It has not verified Tab, wheel, arrows or camera isolation in Chromium; rerun through normal admission after capacity is available. The probe does not claim touch testing or released CSS evidence.

## Nested observer ownership

The shared overflow observer now retains a set of measurement callbacks for each element. The last owner alone unobserves the element, and each affected measurement is invoked once per observer batch. The helper is expanded for readability. The mocked mounted nested test failed both ownership-removal cases in 20261228T062307685Z-59222-y5bse8 and passed those cases plus batch deduplication in 20261228T062357890Z-63607-bsxwrq. The preview suite passed eight cases in 20261228T062357887Z-63608-npjb3r; the neutral AJV/SQLite ownership law passed in 20261228T062421148Z-65571-yw41va. Repo limits are clean. No browser or build ran.

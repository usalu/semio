# Layout Window Options page refresh

The Chromium Editor retry passed boot and demo rendering. The first page publication check timed out. Its screenshot shows Blueprint’s dropdown displaying Page 2 while Blueprint still paints Page 1. The separate clipboard-window failure showed the same mismatch on Preview. The dropdown can render an optimistic draft and publishes the committed value separately through `data-published-value`.

The direct browser actor reports `guest-applied` with zero artifact mutations for a window-only config change. The framework’s refresh classification omitted Layout’s `setActivePage` action. Successful actions of that kind now request the renderer refresh through the existing Window Options path. Rejected actions and unrelated zero-mutation input still owe no refresh.

The focused, managed Bun regression reproduced `none` for an accepted page change before the edit and passed all three neutral cases afterward. The independent Ajv oracle agreed on all three. The browser driver now checks the unique visible combobox’s published attribute and reports displayed and published values separately on timeout. A completed Chromium journey must still confirm that the addressed canvas changes and its sibling stays on its own page.

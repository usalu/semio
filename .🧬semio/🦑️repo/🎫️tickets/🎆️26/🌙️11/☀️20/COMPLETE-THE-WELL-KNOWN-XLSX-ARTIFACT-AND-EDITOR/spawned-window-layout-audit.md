# Spawned Window Layout Audit

The React OS shell refuses a template drop when a spawned program is focused in `ShellHost/layout-hotkeys/handle-template-drop`. Window IDs do encode the owning spawned program (`spawned-program`), but accepting the drop alone cannot produce a working additional window:

- `panel-hosting/mode-windows` renders only the guest window kinds and instances declared by its default layout.
- `spawned-session/document-services` builds refresh requests from that same declared set; a new leaf is filtered out.
- `shell-actions/input-funnel/dispatch-target-and-view-state` reconstructs the dispatched guest window inventory from that same declaration, so the new window is not a valid action target.
- `spawned-session/update-space-panel` replaces the focused spawned program layout with its default whenever focus changes, preserving only the original primary layout. The strict `SpacePanelState` stores no per-program layout or additional window inventory, so the new layout cannot survive switching away and back.

A correct implementation needs an owned, lifecycle-aware per-program layout and dynamic window inventory shared by layout mutation, rendering, refresh and action dispatch, plus a durable workspace representation and reopen behavior. Those changes exceed a localized drop-handler fix. The current refusal must remain until those paths share that authority; routing the drop through the primary session would mutate the wrong app.

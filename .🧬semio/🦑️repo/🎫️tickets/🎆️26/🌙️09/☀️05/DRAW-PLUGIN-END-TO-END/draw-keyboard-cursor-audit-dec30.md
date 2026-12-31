# Draw keyboard cursor follow-up

No additional reproducible defect was established in this pass. `📐️Canvas2dHost/🎯️keyboard-cursor/🟦️.tsx:146–149` releases a held keyboard pointer on Escape when a draft is not marked for application handling, but Draw declares `escape: app` in `✏️editor/🎭️modes/✏️edit/🪟️windows/🖼️canvas/🦀️.rs:457`; therefore the generic branch alone does not establish a Draw defect. A real failure would require an event-sequence reproduction showing its draft metadata and application handler.

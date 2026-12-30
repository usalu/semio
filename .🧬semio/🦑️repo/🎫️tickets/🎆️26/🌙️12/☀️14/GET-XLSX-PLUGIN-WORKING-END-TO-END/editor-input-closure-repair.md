# Editor input closure repair

Restored shared editorTargetWindowId and isEditorControlTarget exports in the renderer input owner. The former selects the nearest authored window identity; the latter reserves native and ARIA controls while respecting a supplied cell boundary. Text-input caret navigation remains handled by the table cell owner; canvas input continues to reserve editable targets.

Recreated the missing neutral table-pick keys and inline-flow fixtures from the current keyboard contract, including text selection, dirty state, composition, prevented keys, controls and both inline directions. An independent Python check confirmed the expected control cases and 192px scroll geometry. With the coordinator’s operation-address fixture correction, the held-input Vitest run passed 63/63 across four suites; focused editor-input Bun tests passed 2/2.

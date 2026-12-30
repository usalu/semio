# Window search keyboard exports

The GraphSession release regression could not load React UI because its public barrel re-exported two absent WindowSearch functions. Both are also used by the live CAD engagement flow. The owners are now implemented in WindowSearch. The active connected editor accepts its own events and refuses nested or foreign key owners, keyboard layers and ambiguous document-level focus. Suggestion keys preserve browser Tab and IME behavior and distinguish opening, closing and applying the inline completion.

The new JSON vectors run through real DOM elements and keyboard events using jsdom. The red package import reproduced the missing export in 20261229T175939515Z-86092-rmv8jj. The two contract tests and the GraphSession add/rename regression passed together in 20261229T180013610Z-87162-clte77, with 40 assertions. These are package and mounted-unit tests. The packaged browser has not yet loaded the updated UI.

The broader selection also re-exposed two existing independent storage-recovery AST tests that expect a provisional-backing producer absent from the live watchdog (20261229T175527441Z-77586-9mjlgn). They are tracked in native-warm-reserve-retry.md and are separate from the actor-host compiler failure.

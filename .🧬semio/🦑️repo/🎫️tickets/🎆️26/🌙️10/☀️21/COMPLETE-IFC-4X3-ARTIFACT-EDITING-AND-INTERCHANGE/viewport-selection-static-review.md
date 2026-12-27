# IFC4x3 viewport selection review

The editor mesh render calls IFC4 geometry render_in_context and discards InteractionView; the geometry module separately provides render_selected_in_context and selection JSON. IFC4x3 Details renders its provider over the whole snapshot without a selection parameter. No source evidence establishes a viewport pick to semantic inspector or reference-navigation workflow, so there is no grounded Playwright locator chain to assert it.

Implement and verify selected rendering, semantic identity propagation and Details reveal before adding an end-to-end pick assertion. Existing demo wall is entity #16 and the current browser test already verifies its mesh draw and snapshot field editing independently.

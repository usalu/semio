# Native pane page lifetime

The native tree scheduler now retires form pages, resource pages and table viewports with their exact pane. Reopening a window ID begins with the default form page, and closing it leaves sibling panes alone even when they render the same body.

The extracted native scheduler failed the first pane retirement on the previous source. After the change its page state matched an independent SQLite register over seven transitions. The native tree-window test also checks that retiring a form page schedules its body again and preserves the sibling resource request. Full native execution remains open.

The view projection now filters form pages, resource pages, table viewports and tool-run cursors to the receiving app's windows. A guest no longer receives the primary app's body-level tree state. The projection matched SQLite for three owner scopes, including both apps using the same body key.

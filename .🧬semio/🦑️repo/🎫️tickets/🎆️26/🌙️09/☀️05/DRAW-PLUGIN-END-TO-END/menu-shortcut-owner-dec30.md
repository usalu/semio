# Menu shortcut ownership

Each shell previously listened globally for F10 without checking which shell owned the event. In a mounted two-shell fixture, F10 from the first canvas focused the second shell compact menu. The menu handler now uses the existing shell input ownership rule before handling F10 or open-menu arrow keys.

The neutral fixture exercises both shells with direct and page-level keyboard events; SQLite independently maps each event to its expected owner. The new test failed on the original code and the complete compact-menu suite passed 7/7.

Separate observation: the compact menu buttons in the two-shell fixture have the same DOM id. This change does not alter those ids.

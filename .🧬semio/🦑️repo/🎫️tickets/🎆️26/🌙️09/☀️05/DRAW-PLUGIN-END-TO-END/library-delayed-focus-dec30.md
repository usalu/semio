# Library focus during delayed loading

When the document list finished loading, its initial-focus effect moved focus to a library control even after the user had moved to a different control outside it. A mounted regression reproduced focus moving from the outside control to New document.

The effect now remembers the element focused when the library mounted and only supplies initial focus if that element is still focused, or focus has fallen back to the page body. Focus already inside the library remains untouched. A neutral fixture and SQLite case expression independently specify both the moved and unchanged cases.

Validation: full mounted DocumentLibrary Vitest suite passed 37/37, including existing initial focus and cancellation-focus tests.

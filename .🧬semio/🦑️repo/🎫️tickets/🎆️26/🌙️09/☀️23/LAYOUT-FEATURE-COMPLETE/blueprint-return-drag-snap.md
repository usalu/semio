# Blueprint drag returned to its starting point

After an object drag crossed the movement threshold, returning exactly to the press point still evaluated snapping. An object that started three points away from a nearby guide could jump onto it during release, creating a document mutation and undo entry despite zero pointer displacement.

The move gesture now keeps its zero world delta and clears its snap lines at the press point. A real displacement still uses the normal snapping candidates. The [language-neutral fixture](/Users/ueli/Documents/semio/✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🖼️canvas/🖐️gesture/🧪️tests/🧫️fixtures/return-drag.json) covers the exact return and a release two points short of it that should snap three points. The native witness confirms that direct SnapIndex evaluation attracts the starting object, then checks the exact return emits no preview or mutation and the genuine move emits one drag mutation.

The independent SQLite geometry witness passed in run `20261227T083725679Z-49485-k7u9wa`. The repository-pinned Rust parser accepted both edited files in `20261227T083725678Z-49486-q1b24z`. The native gesture test awaits execution. The frozen POC and release driver were untouched.

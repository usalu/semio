# PDF accessibility field command wiring

27 December 2026, 13:04 UTC.

The live accessibility panel gained document title and language inputs while the shared panel input helper gained a required localized notice for over-budget values. The new callers still used the old signature. They now pass the localized notice and preserve full source text when it cannot fit in the editor.

Title, language and figure alternative text bindings now explicitly name the committed text field. The PDF action reader resolves the standard `value` payload through that field identity. This uses the same protocol as bookmark titles and attachment descriptions.

The accessibility source contract failed before the repair and all eight panel tests pass now. Pinned Rust parsed the panel and native test source. A native regression exercises the action parser for all three fields and applies the title and language changes through the ordinary mutation route. Six independent pypdf and PyMuPDF fixtures read the exact title, language, bookmark name and figure alternative text. The native regression and the actual browser gesture still await the fresh build.

## 13:15 UTC renderer intent control

A focused Bun fixture executed the actual `UiDocumentStore.emitIntent` entry for the three source bindings. The store preserved the field and object arguments separately from the exact committed string, and ignored activation on these commit inputs. The fixture uses synthetic input records and does not execute the browser event, guest action transport or Rust mutation. [Test](accessibility-field-renderer-intent.ts)

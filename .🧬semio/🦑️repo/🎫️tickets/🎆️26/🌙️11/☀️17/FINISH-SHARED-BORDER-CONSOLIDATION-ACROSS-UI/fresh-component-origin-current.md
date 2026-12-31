# Fresh-component origin tests

Both filesystem origin cases now direct the existing `SEMIO_LAND_CACHE` snapshot-root control into their own ticket-local temporary roots and restore its previous value in `finally`. Snapshot creation and cleanup therefore remain within the owned test directory, without changing the user home or bypassing the filesystem fence. Runtime admission and the lexical forwarding test were not modified.

The exact fresh-component suite passes all 3 tests (18 assertions), including live/snapshot selection, retained claim matching and lexical forwarding. The OS-configured TypeScript root check of the test file reports zero diagnostics.

## File

- [Fresh-component tests](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🏭️fresh-component/🧪️tests/🟦️.ts)

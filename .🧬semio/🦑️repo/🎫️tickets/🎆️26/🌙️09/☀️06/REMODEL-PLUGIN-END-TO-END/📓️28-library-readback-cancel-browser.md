# Browser Library cancellation during archive readback

The existing mounted DocumentLibrary and BrowserLibrary fixture now pauses its declared actor double after copy, inside archive readback. The real UI cancels while that read remains pending; the controlled late response is then released. Managed Chromium and WebKit both observed one discard for that attempt and removal of the provisional holder, with no copied row. An independently reopened IndexedDB retained the exact source archive, source row, blob reference and blob. A subsequent copy successfully committed a distinct archive. The prior cancellation during the copy command remains checked.

Runs: `20261228T175837846Z-2136-112322` (Chromium) and `20261228T175847758Z-2627-0gimw2` (WebKit). The actor and seven-byte input are controlled test doubles; this demonstrates the actual browser Library custody path, not native actor transport, full Remodel reconstruction, or large-archive behavior. No production source changed.

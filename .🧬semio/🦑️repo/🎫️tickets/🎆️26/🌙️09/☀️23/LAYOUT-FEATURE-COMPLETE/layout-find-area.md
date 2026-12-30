# Find navigation for inherited text frames

Find now uses the page's effective bounds when it falls back to the inherited text frame. This fallback also supplies the target for overset text. Local frames use their authored bounds. A missing bounds override preserves the parent frame bounds.

The neutral fixture covers a matching override, stable override precedence, unrelated overrides, a visibility-only override and local frame precedence. SQLite resolves the page coordinates independently. The same fixture is registered for the mounted Find command tests.

- Red `20261228T101133585Z-5872-zwy5xn` returned the original inherited frame area where the page override had moved it.
- Green `20261228T101208149Z-7259-qe5wuv` passed all four cases.
- Find replacement lock fixtures passed again in `20261228T101208201Z-7261-e3k8i9`. The scoped diff check passed in `20261228T101208145Z-7257-k334ef`.

The mounted Find suite remains pending. The active Pages proof predates this live source change.

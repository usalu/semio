# Inactive Rust image maintenance

Inactive compiler preview and retirement previously used the default create-mode Rust partition opener, including historical maintenance. They could therefore allocate a new image while trying to inspect or retire an absent one. Both routes now use the same existing-only opener. It maps only the typed absence of the Rust partition to a schema-defined `image-absent` skip; other errors propagate. An existing image still passes through the same authenticated reservation and exclusive writer custody.

Focused Bun tests passed 13 tests and 1,477 assertions. Shared absent/present/error vectors were validated with Ajv and independent SQLite; the extracted actual dispatcher verifies absence produces a skip before reservation or retirement. No real cache image was opened, created, or removed by these tests.

The recorded Library Rust image recreation at 12:39 remains unattributed. The sealed trampoline eagerly attaches existing recorded images, but cannot create their fixed backing; the automatic idle and warden routes were not shown to invoke this maintenance owner at that time. The change fixes the demonstrated maintenance behavior without asserting it caused that event.

# Windows page test preflight

The page test file is `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs`, owned by `semio-s-artifact-stdio-pdf-page-editor-tests`; the new case is `thumbnail_selection_uses_the_declared_object_domain`. Ordinary `repo test-file --remote-only` requires the requester's platform, so a Darwin requester cannot select a Windows worker through that route.

The declared fleet operation supports explicit cross-platform selection and checks the test receipt against the requested file and remote terminal. Candidate command:

```sh
repo fleet run --on=any --platform=win32-x64 --capability=test --language=en test-file --json -- '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf/🏅️standards/7️⃣1.7/🪆️subsets/🧱️base/✏️editor/🖼️page/🧪️tests/🔬️unit/🦀️.rs'
```

This selects the entire registered file, not just the named case. One operation was submitted after the preflight and refused immediately with exit 2: `no ready checkout candidate for win32-x64`. No worker accepted the operation and no source cut or test receipt was produced. The test did not run. Generated output is in `🗑️generated/windows-page-1210.json` and `windows-page-1210.log`.

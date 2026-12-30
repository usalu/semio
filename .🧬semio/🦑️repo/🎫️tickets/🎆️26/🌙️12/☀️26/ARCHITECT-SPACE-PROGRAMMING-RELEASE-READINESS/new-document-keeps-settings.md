# Preserve settings when starting another document

The browser New Document action previously called the full forget path for each archived document before detaching its folder. That path removes the saved view, persisted window configuration and last picture. The archive itself survives, so reopening could restore document content while losing its saved view configuration.

New Document now collects the unique affected document IDs and detaches their folder bindings without calling the forget path. Explicit removal still calls the forget path. The path uses the existing local-folder mutation and publishes the resulting shell state once. The existing per-document window restore still reads each saved configuration when its document opens.

The neutral fixture includes two saved documents with the active document listed once. Its new component test uses Testing Library's user-event to activate New Document and checks one detach call with the two IDs, no forget or archive removal call, and one reload. It failed before the production change under `20261227T000454351Z-49679-fh7eph`. After the change all 11 browser-document component tests passed under `20261227T000526729Z-51423-n38vk5`. The real Architect browser release is still pending.

The two lower-level saved-view and saved-window suites use a separate renderer Vitest policy. A direct run under the browser-document config did not select them, and loading their own config directly refused absent policy. Their repository-managed test-file request now waits for host capacity. The 11 passed tests are the browser-document component suite.

Starting a new document with no saved bindings now also skips the detach call and reloads when browser storage is unavailable. The new test reproduced the redundant call before the change (`20261227T000910710Z-62539-kr81to`); the complete browser-document component suite then passed 12 tests under `20261227T000924429Z-63121-vm8wqx`. The two lower-level saved-view suites are queued through their managed Vitest owner under `20261227T000825114Z-56202-khku18`.

Architect’s process-local program metadata ID does not key the browser archive. Reference birth in `plugin/🧵️instance/📥️staging/🚪️ingress/🦀️.rs` creates an envelope using the OS document identity. ShellHost reads the parent document ID through `readAppDocumentIdentity()` when binding and archiving a document. The load effect’s empty history is stamped with that live identity. A browser smoke can therefore require a distinct saved archive record after editing the new program.

The existing renderer saved-view and saved-window configuration suites also passed in the managed runner under `20261227T000825114Z-56202-khku18`. Those suites passed 20 and 10 tests respectively.

# CAD Pages packer admission

The shared `static-site` command now accepts the CAD site ID. The site registry supplies its Pages host and English and German metadata. The entry leaves CAD assets, model definitions, extensions, and renderer assets eligible for publication.

The CAD site explicitly selects application-owned document storage. The packer passes that setting to its part loader, so CAD keeps the storage it already uses from the browser shell.

Before creating a staging directory, the command verifies that the input distribution has a nonempty entry page, CAD starter model, component bridge, generated JavaScript binding, receipt, and all three current CAD cores. Each core accepts its raw `.wasm` file or the managed `.wasm.gz.bin` alternative. The command reports missing files and alternatives together. The schema and the filesystem check both reject paths that are absolute, traverse directories, or use backslash separators.

The wrapper resolves source and checkout aliases before packing to reject equal directories and containment in either direction. Each invocation allocates and removes its own temporary directory. The old sibling `<checkout>.packed` can be a supplied distribution without being deleted. The static host serve command still bypasses installation and packing.

The focused CAD fixture and shared static-site tests passed 18 tests with 183 assertions in repo run `20261226T152413601Z-82684-c9r428`. The CAD fixture uses Ajv as an independent schema validator and tests the document storage setting, raw cores, managed gzip cores, missing and empty files, malformed paths, and directory overlap. An actual `static-site cad --dry-run` against the previously packed release refused before staging and identified the missing unversioned guest files.

The CLI packed and published a small CAD-shaped fixture to a disposable checkout in run `20261226T152413601Z-82685-0tdm2i`. The checkout received 14 site files and an ownership receipt. The site manifest selected application-owned document storage, and the original source named `<checkout>.packed` remained intact.

No CAD Pages checkout or deployed release was modified. Native Windows and Linux execution and qualification of a fully packed CAD distribution were outside this verification.

## Versioned release registration

The CAD registry now requests versioned releases and keeps `cad-assets` at its existing URL. The CLI passes the policy to the packer. The site schema requires unique plain directory names and refuses separators, hidden names, control characters, and spaces or periods at the end. The focused schema and admission tests passed three tests with 71 assertions in repo run `20261226T153644041Z-8779-nvx8qn`.

## Checkout edit protection

Before installing a publication, the publisher verifies the current byte length and SHA-256 of every file listed in the previous receipt in one pass, including retained files. A missing file can be replaced or retired. If the next receipt must retain a missing file, publication refuses. Empty files recorded by the prior receipt remain valid.

The regression reproduced the original overwrite risk with a same-length edit to the owned entry page. After the fix, replacing the edited entry or retiring an edited asset failed without changing the checkout. The test also verified dry-run refusal and successful publication after deleting files due for replacement or retirement. The shared and CAD focused suites passed 22 tests with 237 assertions in repo run `20261226T155527354Z-50319-o3n5gq`.

## Installation path boundaries

The shared installer checks add and remove ancestors in the checkout, staging, and backup directories before writing its journal. Recovery validates the held plan before moving files and requires a regular journal file. A missing ancestor can be created. A symlink or regular file in an ancestor position blocks the operation.

Eight focused cases cover installation and recovery for additions and removals through both symlinked and nondirectory ancestors. Refusal preserves the outside directory and existing checkout files. Recovery also leaves its journal available. The combined static-site suite passed 31 tests with 291 assertions in repo run `20261226T160003420Z-60336-t7wr4r`. No symlink checks were skipped on this host. On Windows the test tries a junction if directory symlink creation lacks permission.

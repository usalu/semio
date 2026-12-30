# Blocking calls on the interface thread

Scope: 🖥️terminal, 🎮️registry, 📂️workspace of the dashboard, test code excluded. 📂️workspace has none: its file work is jobs polled with try_recv.

## Were on the interface thread; repaired by apply.py
| path:line (tree before the patch) | call | repair |
|---|---|---|
| 🖥️terminal/🗂️plane/🦀️.rs:532 | read_dir of a ticket folder while painting | folder slot read in the background, loading row |
| 🖥️terminal/📡️sessions/🦀️.rs:364 | ticket_command_is_current | preflight thread, start finishes on its result |
| 🖥️terminal/📡️sessions/🦀️.rs:384 | bind_build_tools | preflight thread, start finishes on its result |
| 🖥️terminal/📡️sessions/🦀️.rs:385 | canonical_path | preflight thread, start finishes on its result |
| 🖥️terminal/🗂️plane/🦀️.rs:245 | starting or dropping a folder watch (canonicalize, thread join) | watch keeper thread |
| 🖥️terminal/🗂️plane/🦀️.rs:248 | starting or dropping a folder watch (canonicalize, thread join) | watch keeper thread |

## Stay, each declared in 🖥️terminal/🧪️tests/🚦️blocking/🔣️.json (line numbers after the patch)
```
allowed 🖥️terminal/🚧️blockers-view/🦀️.rs|start|Watch::start( :252
allowed 🖥️terminal/🚧️blockers-view/🦀️.rs|start|.is_dir() :252
allowed 🖥️terminal/🚧️blockers-view/🦀️.rs|start|.recv() :263
allowed 🖥️terminal/🗂️plane/🦀️.rs|submit|read_receipt( :118
allowed 🖥️terminal/🗂️plane/🦀️.rs|keep|read::watch( :266
allowed 🖥️terminal/🗂️plane/📥️read/🦀️.rs|ticket_folder_files|fs:: :47
allowed 🖥️terminal/🗂️plane/📥️read/🦀️.rs|ticket_folder_files|read_dir( :47
allowed 🖥️terminal/🗂️plane/📥️read/🦀️.rs|ticket_folder_files|.is_dir() :49
allowed 🖥️terminal/🗂️plane/📥️read/🦀️.rs|watch|Watch::start( :162
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|watches|.is_dir() :66
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|watches|Watch::start( :68
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|run|.recv_timeout( :101
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|read|fs:: :118
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|read|read_dir( :118
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|advance|fs:: :192
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|advance|File:: :192
allowed 🖥️terminal/🏗️work/📥️read/🦀️.rs|cancel|read_receipt( :230
allowed 🖥️terminal/🦀️.rs|startup_preferences|load_lenient :70
allowed 🖥️terminal/🦀️.rs|startup_preferences|.recv_timeout( :75
allowed 🖥️terminal/🦀️.rs|run_view|connect_or_start :134
allowed 🖥️terminal/🦀️.rs|run_with|canonical_path( :162
allowed 🖥️terminal/🦀️.rs|run_with|load_lenient :164
allowed 🖥️terminal/📡️sessions/🦀️.rs|preflight|ticket_command_is_current( :403
allowed 🖥️terminal/📡️sessions/🦀️.rs|preflight|bind_build_tools( :405
allowed 🖥️terminal/📡️sessions/🦀️.rs|preflight|canonical_path( :406
allowed 🖥️terminal/📡️sessions/🦀️.rs|poll_daemon|Connection::connect( :1081
allowed 🖥️terminal/🪟️windows/🦀️.rs|new|workspace_key( :186
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|physical_source|fs:: :54,55
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|.lock() :100,101,108,121,123,127,128,129,132,147,148,150,151,156,162,165
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|fs:: :108,121,123,133,147,151,154
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|.is_dir() :108,121,135
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|read_dir( :123
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|.is_file() :140
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_scan|File:: :147
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|source_changes|fs:: :174
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|release_suggestions|.lock() :200,201
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|cancel_suggestions|.lock() :207
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|refresh_suggestions|.lock() :212,213
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|suggestions_revision|.lock() :220,221
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|suggestions|.lock() :235,238,249,251,257,263
allowed 🎮️registry/🔎️source-discovery/🦀️.rs|suggestions|thread::sleep :254
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|ticket_command_is_current|ticket_command_is_current( :32
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|ticket_command_is_current|Fingerprint::of :34
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|graph_is_current|graph_is_current( :104
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|graph_is_current|Fingerprint::of :106
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|graph_is_current|.lock() :107
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|graph_is_current|fs:: :110
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|adopt_basis|.lock() :114
allowed 🎮️registry/🔍️lookup-and-search/🦀️.rs|basis|.lock() :116
allowed 🎮️registry/⚖️run-policy/🦀️.rs|of|fs:: :38
allowed 🎮️registry/⚖️run-policy/🦀️.rs|of|.is_dir() :39
allowed 🎮️registry/⚖️run-policy/🦀️.rs|read|Fingerprint::of :50,54,57
allowed 🎮️registry/⚖️run-policy/🦀️.rs|read|fs:: :55
allowed 🎮️registry/🚀️resolve-and-launch/🦀️.rs|resolve|graph_is_current( :12
```

## Not covered by the scan
- Writing to the terminal itself (stdout), inherent to drawing.
- Calls that block inside another crate under a name the list does not contain; the list is in the JSON and grows with every finding.
- A function that is declared as background and later also called from the interface thread; the declaration names the thread, the scan cannot prove it.

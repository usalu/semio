# Shell task-manager extraction

The root workspace and lock already named the WGPU shell task-manager package, but its package directory was missing while shell-doc-open reexported it. The model, task construction and actor-table presentation were moved from the existing staged task-manager runtime to the new package. The staged runtime retains the OpeningState integration, and shell-doc-open declares the package dependency. No runtime definitions were duplicated.

Focused repo limits run on the package and shell-doc-open: new package passed its source boundary; shell-doc-open test closure measured 3,891 of 4,000 active lines and 231,240 of 262,144 source bytes. The command exited with three unrelated findings: stale root lock dependency entries for store-sync/blob-folder and shell-surfaces/native-archive, and a TRACE- diagnostic marker in the picture-metadata test. No Cargo build was run.

The two stale dependency lines were removed from the root lock and the test metadata sentinel was renamed without changing its assertions. A second focused repo limits run exited 0 with no overages; the two near warnings above remain.

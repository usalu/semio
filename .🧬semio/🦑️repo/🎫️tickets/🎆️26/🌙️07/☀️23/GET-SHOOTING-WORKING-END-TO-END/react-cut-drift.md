# React source drift after planning

Comparing the current live tree to `~/.l/3f08/s/repo-2` found changed World3dHost, PluginRuntime, ShellHost and Canvas2dHost production files. This is post-plan drift, not evidence that the executor omitted it: the executor source custody is not verified.

World drawing plane changes include pixel-based alpha hits and text-bound raster splitting. An acceptance check should render themed world text and verify transparent versus ink hit-testing. PluginRuntime adds child-head and snapshot reads and changes archive-copy dispatch; ShellHost changes file opening from load to copy. A save/open/copy archive round trip with child references would detect an interface or behavior mismatch. The current live files may be changing concurrently; their combination has not been built or validated. Canvas2dHost has a null-to-undefined outline normalization; selection outline rendering with no outline checks it.

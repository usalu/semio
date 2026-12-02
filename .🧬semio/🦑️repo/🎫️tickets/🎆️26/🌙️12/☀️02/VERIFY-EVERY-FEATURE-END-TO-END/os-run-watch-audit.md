# OS headless run watch

The public OS script advertises `os run <bundle>.studio --watch` and explicitly gives it daemon process budgeting. The Rust argument parser accepts it, but the normal binary entry exits with status 1 before opening the bundle. This is a declared workflow that cannot currently execute.

The one-shot runner reads the workflow Pack and SPR, the selected graph nodes' source artifact and config pairs, and the previous run record for dirty-node planning. It writes its outputs under `runs/` and media cache under `cache/`. Its existing integration and unit tests exercise the runner, the tool channel, and the bundle layout.

The related ticket at `26/07/19/HEADLESS-MEDIA-CONTRACT-AND-STUDIO-RUNNER-FOUNDATIONS` is already open. Implement the follow-up in that ticket with a real process regression. A test should observe the initial run, change a selected authored source, see one new run, and establish that run output writes do not retrigger it. It should also exercise cancellation and a temporarily partial Pack/SPR update.

The repo resident watcher already provides native FSEvents, inotify and ReadDirectoryChangesW from one dependency-free Rust tool. Its bounded JSON stream reports overflow, and end of stdin cancels the tool. A launch or reuse decision needs to preserve the OS runner's ability to run independently of the Repo product, while avoiding a second platform-specific filesystem implementation.

The [implementation follow-up](../../../🌙️07/☀️19/HEADLESS-MEDIA-CONTRACT-AND-STUDIO-RUNNER-FOUNDATIONS/studio-watch-follow-up.md) records the OS watch protocol, authored-path scope, Pack/SPR capture and publication recheck. The Repo launcher and Rust lifecycle are connected in source. The [supervisor verification](os-watch-supervision.md) records 9 passing TypeScript tests and a Windows smoke run with the installed native watcher and a test reader. The Rust check stopped before reaching the OS runner as system disk space approached 3 GiB. The compiled runner and a complete Studio watch session remain open.

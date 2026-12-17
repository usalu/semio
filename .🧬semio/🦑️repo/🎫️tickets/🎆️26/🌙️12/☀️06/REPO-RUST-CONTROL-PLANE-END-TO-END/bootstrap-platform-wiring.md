# Bootstrap and Development Container Wiring

The container runs the repository shell bootstrap at creation. Its start and attach hooks invoke the declared workspace targets through `repo run`, and the target declarations call `repo setup devcontainer` with caching disabled. The Linux/macOS shell bootstrap and the Windows PowerShell bootstrap both hand off installation to `repo-mcp:install`, the owner of the paired frontend and dispatcher release.

The Ubuntu base image is pinned by digest. The image chooses the Node archive and digest for amd64 or arm64, checks the digest before extraction, and checks the installed version. The compose service binds the workspace and runs without a privileged container. The development container defines a separate named-volume cache, which is where the filesystem-specific atomic cache publication is intended to run.

The managed static wiring check passed (`20261216T044836695Z-56189-4zm34y`). Docker, Podman, Dev Container CLI and Lima were absent from the local tool path. Fleet readiness found zero available workers, so this check establishes authored launch wiring and leaves actual container startup and Windows/Linux runtime qualification open. The private macOS installation experiment and cross-target metadata checks are recorded in [Dispatcher Platform Qualification](dispatcher-platform-qualification.md).

The Windows Cargo shim now takes the compilation branch with a label and forwards the exit status after the managed invocation. This avoids expanding the exit code while a larger command block is being parsed. The noncompiling branch still goes through the tools registry. The exact launcher source contract passed the Windows branch-order and status-forwarding checks (`20261216T052519245Z-20249-29f6uk`).

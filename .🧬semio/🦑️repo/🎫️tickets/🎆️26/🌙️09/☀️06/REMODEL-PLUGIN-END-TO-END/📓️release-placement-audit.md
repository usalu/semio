# Release compiler placement audit

The local machine configuration names /Volumes/semio-store as its fleet content store. The mount is NFS from the group's shared store; at inspection it had 32,989,656 KiB available, while the repository workspace is on /System/Volumes/Data with 12,792,224 KiB available. The shared store is a content and coordination store, not an accepted compiler placement argument.

The site selection and compiler placement parsers accept the default registered placement or the explicit --compiler-placement=repository; there is no arbitrary path option. The default command is `repo dev browser-site remodel release`. The registered macOS compiler lane resolves from the local cache budget's darwinCompilerParent (short-root x/p) and must have a committed funded child and validated custody; registration does not select the fleet NFS mount. The cache policy retains the host free-space reserve and the repo cache status at inspection said 29.68 GiB below its 41 GiB reserve. Therefore the NFS mount's free space does not establish admission for either local placement.

Fleet status at inspection reported zero registered remote-execution slots and scheduler returned HTTP 401. The dry-run spelling `repo fleet run --dry-run --on any dev browser-site remodel release` was refused as unsupported operation arguments. This does not prove a future ready fleet cannot support an explicitly registered release operation; it establishes no usable route now. Ordinary fleet host samples are not a registered execution slot.

No build, deletion, configuration change or second worktree was performed.

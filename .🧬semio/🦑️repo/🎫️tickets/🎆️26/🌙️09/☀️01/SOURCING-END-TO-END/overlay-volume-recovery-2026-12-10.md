# Overlay Volume Recovery

The repository refused the old mounted overlay image because the root owner was UID 0 while the running account was UID 501. The image was a generated cache with 13,580,451,840 allocated bytes. A read-only audit found only generated snapshot and mirror trees, no nested mounted image, no process command referencing the mount, and no open reader on the mount or backing file visible to the account. The active source capture had used the separate boot-volume fallback.

The repository’s own diagnostic called for detaching and deleting this rejected image. A non-forced detach succeeded. The backing path was then rechecked for the original inode, device and owner before removal. Host free space rose from approximately 16 GiB to 28 GiB while compiling. Calling the normal overlay provisioning function subsequently recreated a mounted, marked, owner-enabled image with the correct user as owner. No held boot-volume snapshot, checkout, or running daemon was removed.

The memory warden later terminated the separate one-core native Cargo test even though its observed 539 MiB was within the 1,754 MiB lease. Its reason was prolonged swap-out under host memory pressure. The storage repair recovered disk headroom, while native and web admission still compete for memory.

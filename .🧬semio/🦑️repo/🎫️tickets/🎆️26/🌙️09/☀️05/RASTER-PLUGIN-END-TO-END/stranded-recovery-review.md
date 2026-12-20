# Stranded Recovery Review

The torn receiver gate observes canonical mount readiness, not all kernel attachments. An unmounted image can therefore be retired before the later stranded-recovery path is reached. The torn verdict `refuse` is also ignored. The later detach helper asserts `deviceAttachedByCaller`, which is not established for an orphan.

Safe recovery requires a fresh complete image inventory, unambiguous exact-path row and device topology, verified absence of mounted volumes and holders, writer custody, a non-forced detach without claiming caller attachment, and a fresh inventory before retirement. The image path alone does not establish that the currently attached backing and the file now at that path have the same inode.

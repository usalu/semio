# Replica Boot Statfs Closure

The boot program runs in two contexts: the repository source loads the canonical statfs reader from the process module, while an installed boot uses a generated, authenticated copy under its entry directory. The old literal import of the installed-only sibling appeared as a required workspace edge to the command closure preflight. Direct live source import was already successful through its fallback.

The boot now obtains the installed reader from the schema-named relative path through a computed URL when present, with the original literal canonical source fallback. No reader was copied into the worktree and no installed boot or gate was changed. The boot version moved from 40 to 41 because the installer refuses different bytes at the same version.

Test-first red run 20261213T225434176Z-37568-o4r8ld identified the installed-only literal. Focused source/installed and schema tests passed in 20261213T225450916Z-37670-kssrtc; actual engine command closure passed 3,739 files in 20261213T225527597Z-37997-oydgqq. An earlier probe named the wrong import barrel and did not execute the closure. Installer and version-policy run 20261213T225601121Z-38524-5u93am passed four tests and 65 assertions after the version bump. No production boot deployment or restart was done.

# Checkout Lane Copy Integrity

The outer public build snapshot used a destination name formed by appending the process ID to the source name. A legitimate sibling with that spelling disappeared when the copy was renamed. The maintained test reproduced the missing member. Regular copies now use an exclusive, randomly named sibling and retain responsibility for its cleanup through publication or failure.

A POSIX symlink update previously removed the lane’s old link before creating the new one. It now stages the link and verifies the live source before atomic replacement. A separate reproducer rewrote a regular file with the same length and restored the original modification time during capture. The old implementation accepted it. The copy now also compares the device and change timestamp. A changing source leaves the previous lane entry available for a retry. The ordinary copy path propagates hard copying errors.

The three regressions passed 18 assertions with the current source on macOS. The wider maintained source-lane suite passed all 33 tests and 191 assertions. Windows symlink execution still needs verification. These changes apply to the graph and command lane from which the public dispatcher reads. [Copy fixture](../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📸️snapshot/🧪️tests/📋️copy/🔣️.json)

# Native ASIF Worker Probe

The worker is on Darwin 27.2.0 with a 228 GiB host volume and about 11 GiB free. Rust declares a 96 GiB logical backing. The active UDRW creator still requires free host space for that entire extent, including when a modern sparse format would allocate much less.

Managed run 20261217T043422105Z-56460-yuvmx1 rejected the APFSX option of the blank-image verb. Run 20261217T043439838Z-56800-r31ffy created the unformatted ASIF successfully. Diskutil interpreted 512m as 512,000,000 virtual bytes. The single-link file occupied 4,194,304 physical bytes and began with the shdw ASIF signature.

Managed run 20261217T043522172Z-57266-ogj6xi attached the exact ticket image without mounting a filesystem and returned disk22. Both the kernel image inventory and the disk property list confirmed one associated external virtual whole disk with no filesystem, no mount and the expected capacity. The probe script refuses to format if any of these facts change.

Apple documents direct unformatted ASIF creation. The diskutil manual describes the noMount attach option and exact byte-size arguments. The mounted helper must independently verify case sensitivity after formatting. [Apple Virtualization documentation](https://developer.apple.com/documentation/virtualization/vzdiskimagestoragedeviceattachment?language=objc) [diskutil manual](https://keith.github.io/xcode-man-pages/diskutil.8.html)

Managed formatting attempt 20261217T043842457Z-60195-elei36 stopped before running the probe script because the repo capacity launcher lacked its fingerprint-reservation function. That owner and the pre-install process imports were repaired in the live source. A retry is in progress.

Managed run 20261217T050156217Z-86758-11j9t1 formatted 103,079,215,104 virtual bytes, wrote independently to both case variants, and detached the image. Peak sampled allocation was 22,360,064 bytes; allocation after detach was 20,242,432 bytes. The exact original image row contained whole disk4, its disk4s2 APFS physical store, and mounted synthesized disk5s1.

Managed remount 20261217T050426392Z-88589-xk4pn1 confirmed ContainerReference=disk5, DesignatedPhysicalStore=disk4s2, PhysicalStores[0].DeviceIdentifier=disk4s2, and Volumes[0].DeviceIdentifier=disk5s1 from diskutil. hdiutil supplied the exact mounted image path and mount. The probe detached without formatting again.

## Sealed tooling acquisition on the worker

The managed Rust reset initially refused the fully verified tooling generation. The actual Bun SQLite lookup returns null when the quarantine table has no matching row. The former undefined-only check silently rejected every unquarantined group. The production query now recognizes both no-row values. Running the ticket diagnostic through repo acquired the exact nine-kernel f96610fe01ce generation and released its pin. The same diagnostic had reproduced the failure against production selection before the change.

Managed reset `20261217T051921089Z-5465-6j4e0q` exited 0 after waiting 19 seconds for host memory admission. It retired one inactive Rust directory image, with zero logical bytes, under exclusive opening and closing resource leases. Quarantine and removal visited the original five entries. The inactive cache path inspection was `["fixed.dmg","m"]`.

## Stranded kernel associations

Run 20261217T052522606Z-11624-31aj10 passed the graph startup lock after tooling publication e7b92e7ed766, then failed on the missing persistent Rust image receipt. The bounded worker probe 20261217T052720430Z-13787-j9nf16 confirmed the actual noMount command fields and exact 103,079,215,104-byte geometry. Run 20261217T052759963Z-14832-4wnvj4 observed two kernel associations under the canonical backing name, including an old whole disk mounted at the preserved birth sibling and an unformatted current whole disk. The current backing had the observed inode, 4 MiB physical allocation and an empty unmounted canonical mount directory.

Managed run 20261217T053158195Z-19495-4yy870 waited for a 512 MiB grant, acquired the same established rollback-journal EX resource lock and matched the original backing and preserved receipt identities. It observed each exact association twice and detached each whole disk without force. The retained and current backing files were preserved, and final inspection found no remaining association. The old retained receipt still names its original backing inode. The ticket input is detach-observed-rust-generations.py.

The ordinary preservation route advanced past the initial blank image and a new backing was actually formatted. Run 20261217T053949059Z-30054-wfnf3b observed the new receiptless ASIF inode 247068120 occupying 21,110,784 physical bytes. Its complete kernel row showed the original physical disk4, APFS store disk4s2 and synthesized container disk5 with disk5s1, with no mounted filesystem. The ordinary opener retained it on the next attempt because it was still attached. Managed run 20261217T054124397Z-31712-c1s56b acquired the same established EX lock, matched the independent APFS store, original whole disk and exact unmounted volume twice, then detached the whole disk without force. The working ASIF source path is being extended to authenticate this formatted-but-unmounted topology during normal birth and accepted cleanup.

The later live Bun run of check-native-asif-laws.ts passed all 16 unpublished preservation vectors and 9 unmounted synthesis vectors against separate Python oracles. It also exercised the production parser using the actual noMount fields and exact disk4/disk5 topology, and refused a foreign physical store. The full storage owner is being republished before a standard build.

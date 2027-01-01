# Local IFC build storage cleanup

The repository scheduler reported hard disk pressure during browser qualification. The cleanup reclaimed 1,968,679,310 bytes across 294 old generated reproduction directories. Each deleted file matched the size and SHA-256 digest of its counterpart in a retained authenticated package. The cleanup skipped recent outputs and paths visible in running process commands. It did not touch source, authenticated packages, the active publication journals or the Pages checkout.

Receipt 20270101T052547835Z-86356-gr9073 records the cleanup. The independent Pages check 20270101T052644583Z-54931-njd8ms verified all 10 R372 assets totaling 7,014,827 bytes and confirmed the active authentication bundles still exist. The scheduler still reported constrained memory after the cleanup.

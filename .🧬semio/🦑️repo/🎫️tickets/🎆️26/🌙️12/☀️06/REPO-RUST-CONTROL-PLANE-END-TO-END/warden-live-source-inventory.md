# Warden Live Source Inventory Digest

A running Warden had loaded 44 source paths at startup. The source schema on disk listed 45 paths after adding the pressure checkpoint module. The running process therefore evaluated successor identity against a different inventory than the program it would start.

Each digest check now reads the authored source inventory from disk through a stable bounded descriptor. It requires the live schema to name itself and the Warden entry, resolves canonical paths inside the workspace, and refuses duplicate, linked, oversized, or changed inputs. It uses a 64 KiB streaming buffer, with schema-owned limits of 256 sources, 1 MiB for the inventory, 4 MiB per source, and 32 MiB for the ordered digest. The inventory is re-read after hashing and compared byte for byte with the original inventory regardless of read chunk boundaries.

The digest remains the first 16 hexadecimal characters of SHA-256 over the listed file bytes in authored order. The private-pipe identity comparison and successor cleanup paths were left intact. The patch can take effect in a Warden that loads the new code. It does not update the algorithm already loaded in PID 15566.

Final source contract run `20261217T084838580Z-85782-fblqz7` passed three tests with 67 assertions in 358 ms. Python hashlib independently confirmed the actual authored inventory and the neutral fixture after adding, reordering and removing a source in the same loaded module. The fixture also refused an external path, duplicate source, missing inventory row, oversized file and linked ancestor. No Warden was started or stopped in these checks, and no new repository promotion was launched for the fix.

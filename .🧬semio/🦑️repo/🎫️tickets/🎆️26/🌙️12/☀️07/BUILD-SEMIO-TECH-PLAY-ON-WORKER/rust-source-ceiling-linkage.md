# Rust Source Ceiling Linkage

Play graph slice run `20261212T234236110Z-59441-xsfn4k` repeatedly failed to import `rustSourceFileCeilingV1` from the native-build source owner. Restored the exact published constant and function from server blob `620a7c988213cf5c47024c13d5daaf0f9828793ac81f8c15122c6fbe556cc160` without replacing other source changes. The physical-read ceiling is the maximum of the authored source boundary and 16 MiB embedded-data limit.

Managed Bun run `20261213T000133975Z-71478-nza4jb` imported both the source owner and its actual native-build importer, and checked inputs below and above the embedded ceiling. The failed captured slice was not modified or restarted.

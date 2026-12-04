# Cargo Capacity Bootstrap Repair

During the retained native run the live repo bootstrap failed because capacity imported missing `cargoSubcommandV1`. A concurrent edit switched capacity to the repository forwarding parser, whose global flag vocabulary missed `-C` and `-Z`; the existing Python-oracle light Cargo fixture exposed the mismatch.

The process cargo-grant owner now provides the single index/subcommand parser with schema-owned value flags. Capacity, Cargo dependency classification and repository forwarding use it. The duplicate forwarding flag list and old helper were removed.

The repo-routed light Cargo suite passed 2/2 (26 assertions, Python oracle); the forwarding suite passed 2/2 (102 assertions, AJV and SQLite oracles). A direct light bootstrap check also passed. The native run was left active and unchanged; this live infrastructure fix is not part of its retained source cut.

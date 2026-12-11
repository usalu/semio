# VDI 3805 Part 20 insulation and power-stage corrections

The [BDH correction bundle](https://www.vdi3805.eu/fileadmin/user_upload/vdi3805/vdi_3805_20_speicher_und_durchlauferhitzer_082021.pdf) applies to the current 2017-02 edition. From January 2019, correction 20-0004 defines 710.15 insulation and correction 20-0006 defines 710.41 power stages. The checks cover each index, populated codes and numeric formats, and the required description when insulation position is 99. Remaining field presence, hierarchy and other correction coverage remain unverified. The bundle identifies 700 as technical data; title synchronization preserves it.

Nine neutral cases matched the production Rust dispatcher and independent SQLite. A native round-trip test and canonical trace were added; large shared Rust execution remains pending.

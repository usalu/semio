# Lighting system frontier

The authored Lighting cohort consists of MEP tray mep-tray-living followed by components cmp-lamp-1 and cmp-lamp-2, all on the same storey in the same building. Both retained IFC captures agree on system #2319, ordered group relation #2320 with members #2315, #2266 and #2274, and building-service relation #2321 referencing building #479. verify-lighting-system.mjs derives the three GUIDs, checks exact source members and building, and compares all three complete rows in both captures. SHA-256 9f76d94597cf6de97b18aa16aa113345f8730500091d8ff14c285ba7a953975b.

The private lighting-system-delta applies to inventory a06fdb9eb74eea817b16d2e358b3af20c6ba666b36578145b01d80c637a7150a; updates SHA-256 ca8ace63c2132c8cfc72ede270efe3c5b04b200a9b3abe613fa1f794b60edc92. It checks tray, type and two terminal receipts, scans source membership one item at a time, proves common source storey and the single served building by bytewise checks, and incrementally authors the three rows. lighting-system-fixture-splice.rs SHA-256 6bf575107673bc200c43ca3766b0887d468d1abdabe106e469b15fee2292570b shows the needed receipt aliases and expected continuation. Rustfmt parsed the candidate; no Rust build or fixture execution was performed.

The next authored occurrence begins with placement #2322 and ends at IFCSPACE #2328 for sp-a1, number 2.01, Roof Space, elevation 5.5.

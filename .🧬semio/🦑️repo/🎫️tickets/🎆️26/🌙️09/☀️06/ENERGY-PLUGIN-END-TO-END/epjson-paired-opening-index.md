# Reciprocal EnergyPlus opening import

The shared epJSON and IDF importer now creates first-match ASCII-case-insensitive indexes for the names used in reciprocal openings. It reuses the opening rows between pairing and decoding and tracks which hosts have accepted openings. A rejected door leaves its side available. Peer lookup and occupied-host checks no longer scan the entire list for each opening. This changes those lookup costs, while wall geometry and construction parsing still contribute to total import time.

Paired rings must now contain the same cyclic boundary. A different start or reversed winding still describes the same shape. A scrambled vertex order with the same coordinate set is reported as a difference. The existing named receipt identifies the side that was discarded.

SQLite independently passed the five shared polygon cases and reciprocal ASCII matching in `20261231T183447390Z-87073-n47vy2`. The registered epJSON opening target adds the same ring fixtures and an invalid-first-door case. Import library and target source budgets passed in `20261231T183553620Z-99815-dz6wza` and `20261231T183553622Z-99814-3yokhs`. Three modified Rust sources parsed in `20261231T183553667Z-99818-uoznoh`, and the current publisher cut passed `20261231T183553620Z-99816-c2u849`. Native execution and application-scale timing remain pending.

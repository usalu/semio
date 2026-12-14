# House Table, WC and Post-Space Frontier

`verify-house-table-wc.py` and `house-table-wc.vectors.json` independently validate both retained IFC4 exports. `inspect-house-post-space.py` enumerates the immediate successor rows in both exports.

The twelfth and last IfcSpace is #3350. Its covering properties and relation occupy #3351–3355. The next publication cohort is three zones: Day #3356 with reference/property set/relation/group through #3360 and members [3251,3276,3289,3302]; Night #3361 through #3365 with members [3314,3326,3338,3350]; Service #3366 through #3370 with members [2328,2335,3243,3263].

The existing paid House fixture seals each space using `previous_space_seal_issued`, publishes optional finishes with `space_finishes_issued`, and extends `space_inventory_issued`. It then invokes `zone_occurrence_issued(&read, space_inventory, previous_zone, &mut zone, cx)` successively, retaining the prior typed zone receipt. The complete authenticated 12-space inventory and last finishes are the prerequisite; IDs alone are not authorization. Findings are source and capture checks only, without Cargo or runtime execution.

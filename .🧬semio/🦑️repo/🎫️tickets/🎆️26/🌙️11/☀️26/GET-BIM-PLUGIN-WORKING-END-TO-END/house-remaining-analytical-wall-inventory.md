# House Analytical Wall Inventory

Both historical IFC4 captures have identical member IDs, polyline IDs and ordered point references for all 30 wall members. The 29 rows after w-a-east are below. Counts include the points listed in the IFC polyline; these IFC polylines are open and have no repeated closure point. Axis and top are read from the authored House DSL. No authored House wall is skipped.

| IFC member | Authored wall | Axis | Top constraint | Polyline | Point references |
| --- | --- | --- | --- | --- | --- |
| #3666 | w-a-north-1-0 | line | roof | #3663 | 4 |
| #3674 | w-a-south | line | roof | #3671 | 4 |
| #3682 | w-a-west-1-0 | line | roof | #3679 | 4 |
| #3816 | w-b-bay | arc | storey-top | #3813 | 130 |
| #3824 | w-b-east-1 | line | storey-top | #3821 | 4 |
| #3832 | w-b-east-2 | line | storey-top | #3829 | 4 |
| #3840 | w-b-north | line | storey-top | #3837 | 4 |
| #3848 | w-b-south | line | storey-top | #3845 | 4 |
| #3856 | w-b-spine | line | storey-top | #3853 | 4 |
| #3864 | w-b-west | line | storey-top | #3861 | 4 |
| #3933 | w-g-bay | arc | storey-top | #3930 | 130 |
| #3941 | w-g-cross | line | storey-top | #3938 | 4 |
| #3947 | w-g-east-1 | line | storey-top | #3944 | 4 |
| #3953 | w-g-east-2 | line | storey-top | #3950 | 4 |
| #3959 | w-g-north | line | storey-top | #3956 | 4 |
| #3965 | w-g-south | line | storey-top | #3962 | 4 |
| #3973 | w-g-spine | line | storey-top | #3970 | 4 |
| #3981 | w-g-wc | line | storey-top | #3978 | 4 |
| #3987 | w-g-west | line | storey-top | #3984 | 4 |
| #3995 | w-u-bath | line | storey-top | #3992 | 4 |
| #4001 | w-u-bath-east | line | storey-top | #3998 | 4 |
| #4070 | w-u-bay | arc | storey-top | #4067 | 130 |
| #4078 | w-u-bedrooms | line | storey-top | #4075 | 4 |
| #4084 | w-u-east-1 | line | storey-top | #4081 | 4 |
| #4090 | w-u-east-2 | line | storey-top | #4087 | 4 |
| #4096 | w-u-north | line | storey-top | #4093 | 4 |
| #4102 | w-u-south | line | storey-top | #4099 | 4 |
| #4108 | w-u-spine | line | storey-top | #4105 | 4 |
| #4114 | w-u-west | line | storey-top | #4111 | 4 |

The first member w-a-east #3658 is a four-point straight roof-attached wall. The remaining set comprises three additional straight roof-attached four-point walls, 23 straight storey-top four-point walls, and three curved storey-top walls with 130 references each. Storey-top is an authored constraint; do not infer a slab attachment merely from the presence of a slab.

Private donor 🗑️generated/ifc-first-structural-wall-source.rs proves only wall index 0 and checks a roof-attached straight axis against OriginalWallElevationGrid and OriginalStoreyLevels. Its source-scope, authored ordering, world transform and typed IfcAnalyticalMemberSource can guide a generalized cursor, but the fixed ordinal and four-point assumptions cannot cover the remaining walls directly. 🗑️generated/ifc-original-structural-member.rs already accepts source-ordered variable vertex counts and emits paid StructuralPoint, LineRow and surface receipts; the three 130-point arcs need a source-bound paid sampled analytical path, not a four-point substitute. OriginalWallShapes and OriginalStoreyLevels remain relevant scoped inputs; roof walls require their matching paid roof grid rather than reuse of index 0. No claim that existing slab proof is a wall-top proof is made.

Comparison run 20261213T060451519Z-30681-udrnde used the previously identified Family-House.ifc and ifc-flight-without-body.ifc, plus current authored House DSL. These are historical capture comparisons and do not execute or compile the staged Rust.

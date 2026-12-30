# Compiler image scoped recovery

After the release ENOSPC, official preview repo cache gc --area=unit-cache --dry-run --reclaim=1GiB --language=en completed as 20261229T172835734Z-4036-m2b0ju. For /Users/ueli/.l/3f08/x/p-16c1dec9/m it identified idle lane pb8fd89 (2.5 GiB, unused 1 h), 2 held lanes and 3 kept lanes; unit hashes of two running compiler lanes were protected. It also proposed retirement of three superseded published build outputs totaling at most 14.81 MiB. This is a point-in-time plan, not a guarantee of reclaim.

The matching supported apply is repo cache gc --area=unit-cache --reclaim=1GiB --language=en. It rechecks owner leases, recent use and pressure pins, but retiring eligible cache incurs rebuild cost and may affect the superseded outputs listed; normal admission may contend with other owners. Online image growth requires exclusive custody and is not appropriate while an image holder remains. No collection was applied, and no active mount or lease was changed.

# Read watch H318 (read started 21:23 by H315: repo show projects --graph-policy=fresh, runner pid 43336; grant 3072 MB)
```
21:34 alive True treeRSS_MB 1209 procs 4 phase source.served last ('facts', '544768', '841640') owners None
  top: [(49134, 1096, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987'), (49135, 17, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987'), (49244, 15, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987')]
```
```
21:41 alive True treeRSS_MB 2823 procs 11 phase source.served last ('facts', '841640', '841640') owners ('70', '376')
  top: [(59343, 684, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987'), (59595, 632, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987'), (61503, 604, '/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987')]
```
## Analysis 21:46 (H318)
- Tree RSS of the read (runner 43336) 1.2 GB (facts verification) -> 2.1-3.7 GB while 9-20 `graph-farm-worker` children run; the parent alone (pid 49134) holds 0.2-1.4 GB, far under its 3072 MB grant.
- The farm is host-funded ("the host gate admits the children one by one"): every child is booked 1536 MB (capacity row `projects` 6396-7458 MB = parent grant + booked children) and measures only 270-400 MB. So the tree sum is not compared to the 3072 MB grant by design (see `farmHeldV1`, `funded`): the read does respect it. No staged fix.
- Real limit of the read: children are admitted 1-2 at a time ("not enough free memory ... short by 6-1400 MB", behind the host's own use, `cargo rPP_bK` 3584 MB booking of pid 24443 etc.): 82 of 376 projects inferred after 21 min, owners 94 of 5491. Waiting for host memory, not a grant breach.
## Samples
```
21:45 alive True treeRSS_MB 4946 procs 14 phase source.served last ('facts', '841640', '841640') owners ('82', '376')
  top: [(59343, 839, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (60569, 648, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (49134, 621, '6a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 show projects --graph-policy=fresh'), (70616, 556, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker')]
```
```
21:54 alive True treeRSS_MB 3253 procs 25 phase source.served last ('facts', '841640', '841640') owners ('149', '376')
  top: [(59595, 566, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (60569, 518, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (69523, 469, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (49134, 401, '6a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 show projects --graph-policy=fresh')]
```
```
22:01 alive True treeRSS_MB 3728 procs 16 phase source.served last ('facts', '841640', '841640') owners ('326', '376')
  top: [(49134, 701, '6a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 show projects --graph-policy=fresh'), (69528, 515, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (59595, 497, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker'), (82811, 430, '06566a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 --semio-role=graph-farm-worker')]
```
```
22:10 alive True treeRSS_MB 1184 procs 4 phase source.served last ('facts', '841640', '841640') owners ('369', '376')
  top: [(49134, 1088, '6a7204f32ee03765d611716fc944ad0dd505a545c0d5005b0997748 show projects --graph-policy=fresh'), (49244, 3, 'i/Documents/semio/framework/modules/process/termination/reaper/script.ts 49134'), (49135, 2, 'i/Documents/semio/framework/modules/process/termination/reaper/script.ts 43336')]
```
```
22:23 alive True treeRSS_MB 2900 procs 19 phase source.served last ('facts', '841640', '841640') owners ('0', '48')
```
```
22:58 alive True treeRSS_MB 2629 procs 22 phase source.served last ('facts', '841640', '841640') owners ('32', '48')
graph-phase:owners:446:5491
[owners] owners 32 of 48 done: 3 present, 0 fetched from the fleet, 29 inferred here (16 running), 16 wanted from the fleet, 0 stale in the fleet
```
## H326 sample 23:12 (11/29)
```
23:12 read 1h49 (runner 43336 / read 49134), source.served, owners 446/5491 unchanged; wave 2 44 of 48 (3 present, 0 fetched, 41 inferred here); host: load 44.7, CPU 27 % user / 72 % sys / 0.8 % idle, swap 41.6 of 43.0 GB used, compressor 16 GB, fseventsd 41 GB (top) / 2.1 GB RSS at 86 % CPU; farm children (nice 5) at 8-17 % CPU each (TIME/etime), parent 22 min CPU in 100 min.
```

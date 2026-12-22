# CAD dependency retirement overlap

The image snapshot's `SemioColorspace`, `SemioImageFrame`, `SemioImageMetadataEntry` and `SemioImageSnapshot` each derive `RetireOwned`; the image snapshot package root also contained four matching `artifact_retire_leaf!` or `artifact_retire_struct!` calls. Those generate conflicting implementations. The coordinator removed those four calls while retaining the distinct `semio_snapshot_retirement!` contract.

A read-only scan of semio subset snapshot definitions and their nearby package roots found no other same-name derive/macro overlap in the current tree (repo tool run `20261221T045716009Z-47130-799akm`). CAD's own named macro targets `CadReference`, `CadNode`, `CadSnapshot`, `CadArtifact` and `CadWorldWindowTransient` do not derive `RetireOwned`. This source scan is not a full Cargo graph or compiler verdict; the active primary check provides that evidence.

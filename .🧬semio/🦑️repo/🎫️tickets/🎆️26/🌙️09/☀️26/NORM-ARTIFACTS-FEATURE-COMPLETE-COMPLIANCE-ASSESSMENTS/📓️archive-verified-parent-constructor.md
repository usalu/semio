# Verified Archive Parent Constructor

ISO pack compilation run `20261212T052227466Z-44086-0pqmm7` found the app instance transferring a `VerifiedDocumentArchiveParent` to a load constructor that had reverted to separate page, member and current-document parameters. The g1-server journal records the load file with prior base SHA-256 `c3c01cea01edab7efbf4d142a8ba87b17bda0d1a8c2776828d4703125aa970e1`; its blob hashes correctly and shows the constructor consuming the verified owner directly. The live file has independent later admission, hydration and current-document changes that must remain.

The constructor now takes the verified owner and moves its pages into the existing paid load owner after caller admission. It creates the empty member archive warranted by the ingress proof, which only produces this token for zero members. It supplies `true` to the current `PagedArchiveParent` identity check because this folder route first validates the mounted document and schema. The caller retains the original option until its existing capacity/work admission succeeds. No full-file rollback or app-instance change was made.

No compiler was run during this repair; the active component build remains responsible for compile verification.

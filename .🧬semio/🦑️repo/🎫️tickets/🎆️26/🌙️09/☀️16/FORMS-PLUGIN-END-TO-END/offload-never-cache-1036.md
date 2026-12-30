# Local-only offload and unit-cache reads

SEMIO_OFFLOAD=never makes rustc offload ineligible and makes fleet-idle slot discovery return immediately null (20261228T103659033Z-16766-q3miqu, 20261228T103840450Z-20511-lhain4). In the rustc unit wrapper, local lookup/restore and fleet cache obtain precede the separately gated offload call; fleet cache configuration does not depend on the offload mode (20261228T103720749Z-17692-9q34kb, 20261228T103727559Z-18064-986hin).

Therefore local-only compilation can still reuse verified matching local or configured usable fleet-cache entries. This does not guarantee a cache hit or eliminate fleet cache and claim waits; custody and output validation remain in force. No build or configuration was changed.

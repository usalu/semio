# Fixed Cache Maintenance Cleanup

The inactive Rust reset entrypoint imports its fixed reset owner directly. The separate maintenance module still supplies the command runner used by refresh and the supported reclaim path. Its unused legacy growth and rotation imports have been removed, while the receipt protocol now comes directly from the reset schema instead of a removed exported constant.

The unreferenced elastic headroom owner and its growth-only tests, obsolete growth-reserve tests, graph grow-and-retry test and obsolete regrow case in the mixed reclaim suite were removed. A source search found no remaining references to the removed growth functions or removed protocol export in repository-library TypeScript and MJS. No managed build or test was run.

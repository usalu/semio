# Graph image headroom investigation

The graph writer closes its image and rethrows `graph-headroom-shortfall`. Its headroom-growth test stubs `growElasticImageForHeadroomV1`, but no implementation of that function exists. The existing elastic headroom module only plans a target; the lower-level native image grow requires a detached image and its own custody, while the repository graph partition uses fixed-backing ownership. Reconnecting the mock to the native operation would bypass the owner contract.

The current graph headroom maintainer already invokes `retireSupersededBuildGraphProgressV1` under exclusive image custody and the scope writer, before selection retirement, when the optional-group scan finishes without partial or refusal and the physical floor remains short. This preserves live holders and protected progress scopes. Existing scenarios cover stale holders, protected scopes, active leases, and directory replacement. The observed headroom refusal needs lease-aware recovery; do not directly delete progress or resize a live image.

No source files or live data were changed during this investigation.

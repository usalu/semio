# Space Final Unit Reclaim Audit

The wmYjLDq live launcher reported the final Space unit running, admitted-wait zero, rustc RSS around 1.3 GiB and sampled CPU activity while Rust image free space was below the soft reclaim threshold. Reclaim protected units held by active compilers. The Rust image headroom admission owner also invokes soft reclaim periodically for an already admitted lease, so concurrent reclaim messages alone do not prove an admission block. A distinct compiler lane q7134ea emitted new Cargo artifacts during this period.

The launcher log subsequently advanced to 251 compiled units, zero running and 1/1 component staged with staging in progress (generated/s-shell-main.log line 11177 at observation). No intervention was indicated. This observation does not establish eventual launcher success.

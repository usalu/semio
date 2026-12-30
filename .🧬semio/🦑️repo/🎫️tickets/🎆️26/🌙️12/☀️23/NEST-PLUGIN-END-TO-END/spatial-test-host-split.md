# Spatial test-host split

The spatial crate's library test host now retains only the two cases that require private lane and judge state. Its public behavior tests and ignored benchmarks are registered as separate `spatial-behavior` and `spatial-bench` integration targets. The original fixture files remain in place.

A source-level boundary check found all 55 original behavior/private test names: 53 public and two private. It also checked the integration registrations and every literal fixture path. `repo limits` reported zero overages and measured the spatial library test host at 3,765 / 4,000 active lines (94%, near), down from the previously reported 5,089 / 4,000.

No native test was started, as requested. The integration targets and their public imports still need compilation and execution under the repository gate; the source-level check is not a Rust type check. The host has 235 active lines of headroom.

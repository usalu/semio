# WGPU component unit graph audit

The live WGPU generation `wSZ6gxv` has 11 Cargo passes for 13 components. Its emitted JSON unit graphs are in `.cache/b/r/m/components/runs/wSZ6gxv/l`. I compared the actual graph entries per pass, including the package, target metadata, mode, effective Cargo profile, platform, sorted feature set and the recursive identities and metadata of its dependency edges. Sorting the edges by their full records removes incidental order. The comparison uses the same workspace paths within this generation.

| Pass | Units | Exact identities seen in an earlier pass | New exact identities |
| --- | ---: | ---: | ---: |
| Flow, Playbook, Procedural | 1,448 | 0 | 1,448 |
| Flow BIM | 851 | 0 | 851 |
| Flow List | 851 | 849 | 2 |
| Flow BRep | 862 | 734 | 128 |
| Flow Dictionary | 851 | 849 | 2 |
| Flow Text | 851 | 849 | 2 |
| Flow Primitive | 851 | 849 | 2 |
| Flow Draw | 851 | 849 | 2 |
| Flow Logic | 851 | 849 | 2 |
| Flow Math | 733 | 731 | 2 |
| Playbook Procedural | 987 | 984 | 3 |

The sum of 9,987 entries represents 2,444 distinct keys. The first combined pass uses an LTO-off prototype profile and the regular passes use ThinLTO. In a control comparison that omitted only the LTO field, the distinct count fell to 2,294, with 142 additional matches in BIM and 8 additional matches in BRep. This control estimates the part of the existing graph difference attributable to that profile field under this equality definition. It does not predict equal link output, real cache hits, link overhead, or the feature graph after a profile or package grouping change.

To verify realized reuse, compare the effective Cargo build and target locations for each pass, count fresh versus wrapper-invoked records, and correlate non-fresh units with wrapper restore or real compiler records. Scope any proposed shared profile to the prototype development mode and measure linker peak memory, physical disk demand, boot latency and component size before evaluating it against the current sequence. Current source receipt, activation, wire and browser checks still apply to the emitted outputs.

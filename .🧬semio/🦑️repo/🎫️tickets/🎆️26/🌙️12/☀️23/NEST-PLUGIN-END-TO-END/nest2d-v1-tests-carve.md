# Nest2D v1 test-unit carve

Scene and interchange public-facing laws now run as separate Cargo integration targets (`scene-laws`, `interchange-laws`) using the original fixture paths. Their imports use the public v1 crate rather than private parent module imports. The one held-projection case that calls private `project_with_held` remains a small unit test with its same fixture. No production API was widened.

`repo limits` after the carve reports the v1 test unit at 4,574 active lines / 4,000 and 34 source files / 32; a further production boundary is necessary. It reports 216,307 source bytes / 262,144. The coordinator owns that further split and the 2D workspace lock.

The scene integration test was correctly selected by `repo test-rust semio_s_artifact_nest_2d_v1::scene_laws::figures_match_the_fixture`; prerequisite source generators and lock refresh ran, then Cargo waited for 2,112 MB while host admission was short by 3,238 MB. The queued owned request was cancelled; no Rust compile or native test result was obtained. Both target builds and the retained private unit test remain to be verified after the production split.

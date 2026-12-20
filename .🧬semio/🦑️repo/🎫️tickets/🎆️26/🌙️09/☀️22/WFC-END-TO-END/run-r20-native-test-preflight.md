# WFC native test preflight

The Bitmap, Grid2D, WFC2D and WFC3D fill test bodies import ToolRunJobPort explicitly, or use its fully qualified name. The semantic-step and solver-exit fixtures are referenced through the engine oracle, and the three checked runtime fixture_text partial vectors resolve from their actual test package manifest directories. This is a static name/path inspection, not a Rust type check.

A scan of literal include_str/include_bytes paths in WFC artifact tests found five missing paths in the WFC3D editor config mutation test. The requested change-orbit fixture exists under 🧭️change-orbit; the test used 🎥️change-orbit. The five strings in 🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🎚️mutate-wfc-wfc3d-1-any-editor-config/🦀️.rs were corrected to the authored directory. The subsequent whole-artifact scan checked 119 literal fixture paths with none missing (run 20261220T182505357Z-15952-etnkks). No native build was launched.

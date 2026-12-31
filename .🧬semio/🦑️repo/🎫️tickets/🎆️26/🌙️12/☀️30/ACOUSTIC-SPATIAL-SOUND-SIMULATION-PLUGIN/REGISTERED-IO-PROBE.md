# Acoustic registered native IO probe

The component test installs the assembled Acoustic plugin into PluginRuntime, finds its registered Acoustic/STL entries and runs both through the original-owner IO harness. It checks lossy diagnostics, the twelve STL facets, and preserved room dimensions after reimport.

The native PluginRuntime exposes no direct IO-dispatch entry point. The builtin io-run job uses the original-work job registry admission and stepping machinery. This test follows the existing Puzzle registered-route fallback and does not exercise that job dispatcher.

The added test dependencies are already present in the Hub workspace lockfile. Their component dependency list still needs lockfile refresh. Manifest relative paths were checked. Rust formatting and compilation remain unverified: rustfmt was unavailable on the light tool path, and the managed tool request was cancelled while waiting for machine capacity.

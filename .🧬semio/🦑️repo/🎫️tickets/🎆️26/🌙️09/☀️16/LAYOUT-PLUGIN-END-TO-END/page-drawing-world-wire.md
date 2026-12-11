# Rendered Canvas Pointer Coordinates

Layout down, move and up preserve optional host `worldX`/`worldY` values through the action bridge. Down retains shift, alt, control and meta; move retains shift and alt. Missing world coordinates remain absent, and the shared projection rejects half-present or invalid pairs. Host shift supplies selection extend unless explicit extend was provided. Normal down and move hit tests use the shared rendered-world projection.

Eight neutral bridge fixture rows and two hit-test rows were added. An independent Python check validated the bridge fixture expectations and hit fixture structure; actual Rust bridge, handler and DSL tests were not run because no duplicate heavy build was requested.

# Board projection review

The board scene retains projected cycle edges and direction through edge kinds. Portless ring tests verify endpoint resolution, not interactive behavior. The shared Board engine rejects self-node connections and duplicate ordered pairs, permits output fan-out, and replaces occupied targets for ordinary wire drags; see `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🎲️board/⚙️engine/🔗️engine-connection-and-hit-test/🦀️.rs`. These restrictions are shared Puzzle behavior.

The Rewriting projection had collapsed input and output handles for undirected named ports because they used the same ID. Both directions now have distinct handles when a port appears in both lists, with their IDs decoded to the same logical port. Existing directed-only IDs remain unchanged. Rule-view projection also includes undirected and unconstrained ports in both directions on each rule pane; fixed-direction ports stay on their corresponding side. The language-neutral `bidirectional.json` fixture, checked independently with serde_json and the board snapshot decoder, covers a port occupied in both directions. Targeted Rust tests have been requested; see the release coordinator for their result.

Edge role text is present in the projected snapshot, but its visible rendering is a separate shared Board renderer issue and does not establish an engine parity failure.

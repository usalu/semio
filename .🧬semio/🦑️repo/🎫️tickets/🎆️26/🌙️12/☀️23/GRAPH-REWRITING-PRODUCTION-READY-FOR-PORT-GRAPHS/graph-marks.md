# 🎨️ Node graph marks

A domain-neutral addition to `NodeGraphScene` (`🧰️framework/🔨️modules/🖱️ui/🎬️scene/🎬️scenes/🕸️node-graph`).

```rust
pub marks: Vec<NodeGraphMark>                      // empty by default, omitted from the wire when empty
pub struct NodeGraphMark { pub target: String, pub tone: NodeGraphMarkTone, pub label: Option<String> }
pub enum NodeGraphMarkTone { Added, Removed, Kept, Forbidden, Matched, Focused, Muted }
```

- `target` uses the ids `highlighted` uses: a node id, an edge id or `{nodeId}@{portId}`.
- Several marks may name one target. Precedence: focused, forbidden, removed, added, matched, kept, muted. The strongest tone is drawn; every distinct label is shown, in precedence order, joined by `; `.
- Marks travel in their own scene lane (`marks`, `framework.scene.nodeGraph.marks`), present only when non-empty.
- Every tone has a theme colour (`marks` in the styling tokens, `--color-mark-<tone>`) and a cue that works without colour, in light and dark:

| Tone | Line | Glyph |
|---|---|---|
| focused | solid, double | target |
| forbidden | dash-dot | cross |
| removed | dashed | minus |
| added | solid, wide | plus |
| matched | dotted | dot |
| kept | solid, thin | equals |
| muted | sparse dots, veil | ring |

- Marks are drawn outside the selection ring, and over a wire's selection or hover colour, so both stay visible.
- `label` is localized text from the app, exposed as hover text and to assistive technology.
- The framework knows nothing about rewriting.

# Desktop CAD interaction audit

## Ellipse second axis is clipped instead of represented

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs`, `commit_point` calculates the perpendicular second-axis radius, then clamps `minor / length` to 1 (lines 533–544). Create an ellipse with center (0, 0), first axis endpoint (2, 0), and second axis endpoint (0, 4). The result is a radius-2 circle, not the ellipse passing through both selected axis endpoints. The same defect affects elliptic arcs.

A focused neutral fixture should specify these three points and assert scene bounds [-2, -4, 2, 4], with a third-party ellipse oracle. Normalize the axes by exchanging major and minor directions when needed, and compute arc parameters in the normalized frame. The finding is source-derived; no running desktop reproduction or test was executed.

The editor now normalizes both chosen axes before creating or previewing the entity. The typed axis entry uses the same normalization. Elliptical arc previews and saved parameters follow the normalized frame. The neutral fixture covers both axis orders, elliptical arc endpoints, typed radius and typed ratio. Three.js independently checked all five cases. The native editor test was discovered and queued as 62725.

An isolated Rust harness for the shared axes helper was submitted through the repository tool registry. Its compiler operation required a 3584 MB admission grant, so it was cancelled to leave the full release and editor regression ahead. No native run result is claimed.

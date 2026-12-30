# 04 — offset and shell of partial sphere, torus and cone faces

Refusal `offset.seamed-surface-unsupported` is removed. The result is exact, so there is no `adjusted` report.

## What changed (`B/🛠️operations/↔️offset`)
- New `🧭️supports/🦀️.rs`: vertex = Newton point on all adjacent offset surfaces; line/circle edges keep axis and parameterization (tangent edges need no surface intersection); p-curves keep their seam side; surface-surface intersection stays as fallback for other curves.
- `⏱️jobs`: rebuild uses it; an open shell face tangent to a kept face no longer bounds the cavity; a solid without creases gets no rounding pass (identical result).
- Law fixture: `blended` rows and `coneOpenBase` (analytic volumes, confirmed with manifold-3d under node; bun was not available), Rust and TypeScript tests.

## Not verified
Nothing compiled or run in Rust. Needs verdict: `semio-framework-3d-brep-offset` tests (law and unit), `🟦️.test.ts` under bun, engine operation-job tests, `✏️s` shell-orientation and generation3d brep-feature tests.

## Not covered
Edges that are neither line nor circle and lie between tangent supports still fail in surface intersection (none produced by the constant fillet; oblique variable-fillet conics could). No fitted fallback was added. `OffsetFaceJob` (single face) is unchanged.

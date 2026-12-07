import { expect, it } from "vitest";
import { commandRoutesThroughInputFunnelV1 } from "C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🔩️plumbing/🔀️example-switching/🟦️.ts";
import rows from "C:/semio/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🔒️shell-option-locks/📚️example-offers-and-switching/command-routing.json";
it("routes per fixture", () => { for (const r of rows) expect(commandRoutesThroughInputFunnelV1(r.command, r.kind), r.command).toBe(r.funnel); });

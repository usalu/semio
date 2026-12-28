import { expect, test } from "bun:test";
import fixture from "./supersede-cancellation.json";
import { SupersedeGateV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️static-site/🚧️supersede/🟦️.ts";
const ready = async (gate: SupersedeGateV1) => { for (let i=0; i<20 && !gate.current(); i++) await Promise.resolve(); expect(gate.current()).not.toBeNull(); };
const setup = () => { const gate = new SupersedeGateV1(); gate.connect({ capture: () => ({ name: fixture.name, alive: () => true, current: () => true, atRisk: async () => true, save: async () => fixture.saved as "saved" }) }); return gate; };
test("retirement cancels a pending question and a newer request can proceed", async () => { const gate=setup(), first=gate.allow(); await ready(gate); expect(await gate.allow()).toBe(false); gate.cancel(); expect(await first).toBe(false); const next=gate.allow(); await ready(gate); gate.current()!.answer("continue"); expect(await next).toBe(true); });
test("a successful save authorizes the captured document", async () => { const gate=setup(), next=gate.allow(); await ready(gate); gate.current()!.answer("save"); expect(await next).toBe(true); });

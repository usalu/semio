import { describe, expect, it } from "bun:test";
import { createDocumentSwitchesV1 } from "../../🔀️document-switch/🟦️.ts";
import { leftByChoiceV1, reportDroppedHostEffectsV1 } from "../🟦️.ts";

/** 📣️ A pass dropped now, whose owner was captured after `made` choices. */
const told = (switches: ReturnType<typeof createDocumentSwitchesV1>, made: number, effects: readonly unknown[] = [{ setActiveUtility: {} }]) => {
  const notices: string[] = [];
  reportDroppedHostEffectsV1(effects, true, "en", (text) => notices.push(text), leftByChoiceV1(made, switches.choiceMark()));
  return notices.length;
};

describe("effects dropped after another document was chosen", () => {
  it("says nothing while the choice runs or once it has replaced the view the pass belongs to", () => {
    const switches = createDocumentSwitchesV1(), before = switches.choiceMark().made;
    const choice = switches.begin("Blank Drawing"), during = switches.choiceMark().made;
    expect([told(switches, before), told(switches, during)]).toEqual([0, 0]);
    choice.end();
    expect([told(switches, before), told(switches, during)]).toEqual([0, 0]);
  });
  it("still tells a person whose change is lost without their doing", () => {
    const switches = createDocumentSwitchesV1();
    switches.begin("Blank Drawing").end();
    expect(told(switches, switches.choiceMark().made)).toBe(1);
    const before = switches.choiceMark().made;
    switches.begin("", "covering").end();
    expect(told(switches, before)).toBe(1);
  });
  it("says nothing about a pass that had nothing to lose", () => {
    const switches = createDocumentSwitchesV1();
    expect([told(switches, 0, ["requestSync"]), told(switches, 0, [])]).toEqual([0, 0]);
  });
});

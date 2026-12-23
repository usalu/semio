/** 🚧️ Every stable turn-refusal code the job runtime raises has its words in every shell language; Ajv is the independent oracle of the table's shape. */

import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { turnRefusalNoticeV1 } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🟦️.ts";
import notices from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🚧️turn-refusal/🔣️.json";
import { windowFaultFromError, windowFaultTextV1 } from "../../🧱️elements/🏛️ShellHost/🩺️fault/🟦️.ts";
import verdictSource from "../../../../../../../🔨️modules/🧵️job/🚧️turn-verdict/🦀️.rs?raw";

const raised = [...verdictSource.matchAll(/_CODE:&str="([^"]+)";/g)].map((match) => match[1]!);

describe("turn refusal notices", () => {
  it("has English and German words for exactly the codes the guest raises", () => {
    expect(raised.length).toBe(4);
    const schema = { type: "object", additionalProperties: false, required: raised, properties: Object.fromEntries(raised.map((code) => [code, { type: "object", additionalProperties: false, required: ["en", "de"], properties: { en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } }])) };
    expect(new Ajv({ strict: true }).compile(schema)(notices)).toBe(true);
    expect(turnRefusalNoticeV1("plugin.internal")).toBeUndefined();
    expect(turnRefusalNoticeV1("toString")).toBeUndefined();
  });

  it("shows the localized words on a window that carries one of them", () => {
    for (const code of raised) {
      const fault = windowFaultFromError({ fault: { code, message: "diagnostic" } });
      expect(windowFaultTextV1(fault, fault.message, "de")).toBe(turnRefusalNoticeV1(code)!.de);
      expect(windowFaultTextV1(fault, fault.message, "en")).toBe(turnRefusalNoticeV1(code)!.en);
    }
  });
});

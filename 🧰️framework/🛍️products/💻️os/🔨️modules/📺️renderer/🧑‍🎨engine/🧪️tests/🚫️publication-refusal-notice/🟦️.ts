/** 🚫️ The publication refusal the guest raises has its words in every shell language; Ajv is the independent oracle of the table's shape. */

import Ajv from "ajv";
import { describe, expect, it } from "vitest";
import { publicationRefusalNoticeV1 } from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🚫️publication-refusal/🟦️.ts";
import notices from "../../🧱️elements/🛠️ShellHelpers/🏷️labels/🚫️publication-refusal/🔣️.json";
import groupSource from "../../../../🔌️plugin/🧩️composition/📬️publication/🤝️group/📦️owner/🦀️.rs?raw";

const raised = [...new Set([...groupSource.matchAll(/FaultCode::new\("(plugin\.publication\.[a-z-]+)"\)/g)].map((match) => match[1]!))];

describe("publication refusal notices", () => {
  it("has English and German words for exactly the codes the guest raises", () => {
    expect(raised).toEqual(["plugin.publication.refused"]);
    const words = { type: "object", additionalProperties: false, required: ["en", "de"], properties: { en: { type: "string", minLength: 1 }, de: { type: "string", minLength: 1 } } };
    expect(new Ajv({ strict: true }).compile({ type: "object", additionalProperties: false, required: raised, properties: Object.fromEntries(raised.map((code) => [code, words])) })(notices)).toBe(true);
    expect(publicationRefusalNoticeV1("plugin.internal")).toBeUndefined();
  });
});

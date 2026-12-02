import { expect, test } from "bun:test";
import Ajv2020 from "ajv/dist/2020";
import law from "../📐️.json";
import schema from "../🔣️.json";

test("append retirement admits terminal metadata at its full width", () => {
    const validate = new Ajv2020({ strict: true }).compile(schema);
    expect(validate(law)).toBe(true);

    const headerIdentity = [[17, 3], [29, 7]];
    const metadata = [...headerIdentity.map(([address, length]) => [1, address, length]), [0, 0]].flat();
    const cases = [
        { name: "denied", items: 0 },
        { name: "invalid" },
        { name: "cachedInvalid" },
        { name: "underDepth", begin: true, depth: 0 },
        { name: "underCopy", copy: metadata.length - 1 },
        { name: "clear" },
        { name: "cachedComplete", items: 0 },
    ];
    let closing = false;
    let invalid = false;
    let pending = true;
    const turns = cases.map(({ name, begin = false, items = 1, depth = 1, copy = metadata.length }) => {
        closing ||= begin;
        let work = 0;
        if (items && pending) {
            if (!closing) {
                work = Number(!invalid);
                invalid = true;
            } else if (depth && copy >= metadata.length) {
                work = 1;
                pending = false;
            }
        }
        return { case: name, work };
    });
    expect({ turns, copyWords: metadata.length, headerIdentity }).toEqual(law.closeLaw);
    expect(validate({ ...law, closeLaw: { ...law.closeLaw, copyWords: 0 } })).toBe(false);
});

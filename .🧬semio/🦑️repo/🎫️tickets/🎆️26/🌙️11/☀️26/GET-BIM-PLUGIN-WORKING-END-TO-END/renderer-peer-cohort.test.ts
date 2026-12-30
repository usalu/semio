import { expect, test } from "bun:test";
import Ajv from "ajv";
import { busySignTextV1, createBusySignV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏳️busy-sign/🟦️.ts";
import { actsOncePerPressV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/⏸️held-command/🟦️.ts";
import { hexColourV1 } from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎨️hex-field/🟦️.tsx";
import colours from "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎨️hex-field/🧪️tests/🧫️fixtures/🔣️.json";

test("busy sign and command repeat contracts", () => {
 expect(busySignTextV1("de-CH")).toBe("Wird ausgeführt…");
 expect(busySignTextV1("en")).toBe("Working…");
 const sign=createBusySignV1(1000),finish=sign.begin(); expect(sign.shown()).toBe(false);finish();finish();expect(sign.shown()).toBe(false);
 expect(actsOncePerPressV1("cut",[])).toBe(true);expect(actsOncePerPressV1("draw",[{id:"draw",kind:"mutation"}])).toBe(true);expect(actsOncePerPressV1("zoom",[])).toBe(false);
});
for(const row of colours) test(row.typed||"empty",()=>expect(new Ajv().validate({const:row.colour},hexColourV1(row.typed))).toBe(true));

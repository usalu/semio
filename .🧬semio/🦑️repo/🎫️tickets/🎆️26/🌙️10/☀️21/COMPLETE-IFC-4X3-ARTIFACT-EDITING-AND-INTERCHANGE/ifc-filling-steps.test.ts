import { expect, test } from "bun:test";
import { readFile } from "node:fs/promises";
const root = `${process.cwd()}/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any`;
const { parseIfc4x3Step } = await import(`${root}/🚪️io/step.ts`);
const author = await import(`${root}/🧬️schema/🏗️authoring/wall.ts`);
test("large source retains bounded yielding through filling admission", async () => {
  const snapshot = await parseIfc4x3Step(await readFile(new URL("./ifc-wall-opening-authored.ifc", import.meta.url), "utf8"));
  for (let i=0; i<3000; i++) snapshot.entities.push({ id: 1000n + BigInt(i), name:"IFCMATERIAL", complex:[], args:[{kind:"string",value:"Sample"},{kind:"unset"},{kind:"unset"}] });
  const iterator = author.insertIfc4x3DoorFillingSteps(snapshot,{hostId:21n,openingId:33n,doorGuid:"0PPPPPPPPPPPPPPPPPPPPP",relationGuid:"0QQQQQQQQQQQQQQQQQQQQQ",name:"Door panel",thickness:0.05});
  let count=0, step=iterator.next(); while(!step.done) { count++; step=iterator.next(); }
  expect(step.value.entities.added).toHaveLength(12); expect(count).toBeGreaterThan(3000);
  console.log(`filling-yield-count ${count}`);
});

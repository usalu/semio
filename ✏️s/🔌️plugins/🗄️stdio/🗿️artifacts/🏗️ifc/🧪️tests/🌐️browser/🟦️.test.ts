import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔍️checkpoint/panel.dom.test.tsx";
import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔍️checkpoint/panel.test.tsx";
import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/👥️two-human/🧩️opened/🔍️checkpoint/ui.test.ts";
import "../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🏛️ShellHost/✅️check-in-sync/🔍️checkpoint/🟦️.test.ts";
import { expect,test } from "bun:test";
import { validateIfcCheckpointArgumentsV1 } from "./🟦️.ts";
test("checkpoint journey requires one explicit kind, locale and output",()=>{
 const valid=["--hub","http://hub","--serve","http://site","--kinds","ifc","--locale","de","--out","result"];
 expect(()=>validateIfcCheckpointArgumentsV1(valid)).not.toThrow();
 for(const bad of [valid.slice(0,-2),[...valid,"--locale","en"],valid.map(x=>x==="de"?"fr":x),valid.map(x=>x==="ifc"?"ifc,other":x)])
  expect(()=>validateIfcCheckpointArgumentsV1(bad)).toThrow();
});

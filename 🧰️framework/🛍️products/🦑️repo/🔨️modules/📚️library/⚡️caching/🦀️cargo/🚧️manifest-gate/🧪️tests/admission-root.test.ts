import {expect,test} from "bun:test";
import {readFileSync} from "node:fs";
import {crateRootEscapesV1} from "../🟦️.ts";

test("the native CLI admission package has a standalone crate root",()=>{
 const source=readFileSync(new URL("../../../../🏗️build/⌨️command/🛂️admission/🦀️.rs",import.meta.url),"utf8");
 expect(crateRootEscapesV1(source)).toBe(false);
});

import {expect,test} from "bun:test";
import {prepareOwnerClosureV1,instantiateOwnerClosureV1} from "../🟦️.ts";
import fixture from "./🔣️fixture.json";

test("extracted owner resolves literal relative dynamic imports from its source module",async()=>{const owner=instantiateOwnerClosureV1(await prepareOwnerClosureV1({moduleUrl:new URL("./📜️owner.ts",import.meta.url),owner:"owner",provided:[]}),{});expect(await owner()).toEqual([fixture.value,"b"]);});

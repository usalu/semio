import {expect,test} from "bun:test";
import equal from "fast-deep-equal";
import fixture from "./🔣️window-keys.json";
import {browserActorWindowPatchKeysV1} from "./🪟️window-keys.ts";

test("shell patch keys track the exact active session and live window roster",()=>{
 const {owner,extras}=fixture;
 expect(equal([...browserActorWindowPatchKeysV1(owner,owner,extras)],fixture.accepted)).toBe(true);
 expect(equal([...browserActorWindowPatchKeysV1(owner,owner,[])],fixture.base)).toBe(true);
 expect(equal([...browserActorWindowPatchKeysV1(owner,{...owner,instanceId:8},extras)],fixture.base)).toBe(true);
 expect(equal([...browserActorWindowPatchKeysV1(owner,{...owner,pluginId:"other"},extras)],fixture.base)).toBe(true);
 expect(equal([...browserActorWindowPatchKeysV1(owner,{...owner,app:{...owner.app,id:"other"}},extras)],fixture.base)).toBe(true);
});

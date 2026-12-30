import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import targets from "../../../../../../../🏢️semio-tech/🔣️jack/🧪️tests/mobile-graph-targets.json" with {type:"json"};
import {touchPointsV1,requireSiteIdV1} from "./fresh-mobile-target-policy";

test("neutral mobile offsets match the independent SQLite coordinate oracle",()=>{
 const center={x:100,y:120},db=new Database(":memory:");try{const oracle=db.query("select ?1+?3 as x, ?2+?4 as y"),expected=targets.node.offsets.map(([x,y])=>oracle.get(center.x,center.y,x,y));expect(touchPointsV1(center,targets.node.offsets,targets.viewport)).toEqual(expected);expect(()=>touchPointsV1({x:1,y:1},targets.node.offsets,targets.viewport)).toThrow();expect(()=>touchPointsV1({x:NaN,y:1},targets.node.offsets,targets.viewport)).toThrow()}finally{db.close()}
});

test("a candidate must carry the caller's exact site identifier",()=>{
 expect(requireSiteIdV1("0123456789abcdef","0123456789abcdef")).toBe("0123456789abcdef");expect(()=>requireSiteIdV1("0123456789abcdef","fedcba9876543210")).toThrow();expect(()=>requireSiteIdV1("old","old")).toThrow();
});

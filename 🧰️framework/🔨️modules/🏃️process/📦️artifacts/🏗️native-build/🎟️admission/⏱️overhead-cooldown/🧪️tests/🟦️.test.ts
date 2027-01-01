import {test,expect} from "bun:test";
import {Database} from "bun:sqlite";
import cases from "./🔣️.json";
import room from "./room.json";
import {overheadGrowthMayReuseTimeoutV1,overheadGrowthRoomV1,skipOverheadGrowthV1} from "../🟦️.ts";

test("timed-out overhead growth reuses constrained smaller asks and retries when room improves",()=>{
 const db=new Database(":memory:");try{for(const row of cases){const expected=db.query("SELECT ?1 >= 100 AND ?1 < 100 + ?2 AND ?3 = 1024 AND (?4 >= 50 OR (?5 IS NOT NULL AND ?5 < ?4)) AS skip").get(row.now,row.wait,row.allowance,row.extra,row.room??null) as {skip:number};expect(Boolean(expected.skip),row.name).toBe(row.skip);expect(skipOverheadGrowthV1({at:100,allowance:1024,extra:50},row.now,row.allowance,row.extra,row.wait,row.room??undefined),row.name).toBe(row.skip);}expect(skipOverheadGrowthV1(undefined,100,1024,50,100)).toBe(false);}finally{db.close();}
});

test("unknown host availability remains unknown for growth cooldown",()=>{
 const db=new Database(":memory:");try{for(const row of room){const host={floorMegabytes:row.floor,interactiveReserveMegabytes:row.reserve,...row.available===null?{}:{availableMegabytes:row.available}};const oracle=db.query("select ?1 - ?2 - ?3 as room").get(row.available,row.floor,row.reserve) as {room:number|null};expect(overheadGrowthRoomV1(host)??null).toBe(oracle.room);expect(oracle.room).toBe(row.expected);}expect(overheadGrowthRoomV1(undefined)).toBeUndefined();}finally{db.close();}
});

test("missing availability does not skip an attempted growth",()=>{
 const missing={floorMegabytes:100,interactiveReserveMegabytes:200};
 expect(overheadGrowthMayReuseTimeoutV1(missing,50)).toBe(false);
 expect(overheadGrowthMayReuseTimeoutV1(undefined,50)).toBe(true);
 expect(overheadGrowthMayReuseTimeoutV1({...missing,availableMegabytes:320},50)).toBe(true);
 expect(overheadGrowthMayReuseTimeoutV1({...missing,availableMegabytes:400},50)).toBe(false);
});

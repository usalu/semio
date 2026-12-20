import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import {exportSqliteDatabase,importSqliteDatabase} from "@semio-tech/framework/io/sqlite-snapshot";
import {parseProcess3dArtifact} from "../../../../🧬️schema/🟦️.ts";
import {process3dSnapshotFromSqliteDatabase,process3dSnapshotToSqliteDatabase} from "../🟦️.ts";
import {process3dSqliteFixture} from "./🧰️support/🟦️.ts";

test("wet cure and through profile survive independent SQLite and preserve binary words",async()=>{
 const fixture=process3dSqliteFixture("3ff0000000000000"),machine=fixture.workshop.machines[0]!,template=machine.capabilities[0]!,pose=fixture.stockPose;
 const negativeZero={bits:0x8000000000000000n},tiny={bits:1n},nan={bits:0x7ff8000000000001n},one={bits:0x3ff0000000000000n};
 machine.capabilities.push({...template,id:"cure",recipe:{recipe:"wetCure",duration:"duration",width:"width",depth:"depth"}});
 machine.capabilities.push({...template,id:"profile",recipe:{recipe:"throughProfile",process:"plasma",edgeStart:true,kerf:"kerf",nozzleDiameter:"nozzle",standoff:"stand",maxStandoff:"maximum",maxThickness:"thickness",maxLength:"length"}});
 fixture.stepPayloads.push({id:"cure",label:"Cure",input:"stock",enabled:true,measure:{measure:"wetCure",durationSeconds:negativeZero,blanketWidth:tiny,blanketDepth:nan,pose}});
 fixture.stepPayloads.push({id:"profile",label:"Profile",input:"cure",enabled:false,measure:{measure:"throughProfile",process:"plasma",edgeStart:true,kerf:one,nozzleDiameter:tiny,standoff:negativeZero,maxStandoff:one,maxThickness:one,maxLength:one,path:[[negativeZero,tiny],[nan,one]],pose}});
 const expected=parseProcess3dArtifact(fixture),projected=await process3dSnapshotToSqliteDatabase(expected),sqlite=Database.deserialize(await exportSqliteDatabase(projected),{safeIntegers:true});
 try{
  expect(sqlite.query("PRAGMA foreign_key_check").all()).toEqual([]);
  expect(sqlite.query("SELECT duration_seconds_ieee754_bits, blanket_width_ieee754_bits, blanket_depth_ieee754_bits FROM process3_measure_wet_cure").get()).toEqual({duration_seconds_ieee754_bits:BigInt.asIntN(64,negativeZero.bits),blanket_width_ieee754_bits:1n,blanket_depth_ieee754_bits:BigInt.asIntN(64,nan.bits)});
  expect(sqlite.query("SELECT process, edge_start, path_0_0_ieee754_bits, path_0_1_ieee754_bits, path_1_0_ieee754_bits, path_1_1_ieee754_bits FROM process3_measure_through_profile").get()).toEqual({process:"plasma",edge_start:1n,path_0_0_ieee754_bits:BigInt.asIntN(64,negativeZero.bits),path_0_1_ieee754_bits:1n,path_1_0_ieee754_bits:BigInt.asIntN(64,nan.bits),path_1_1_ieee754_bits:BigInt.asIntN(64,one.bits)});
  expect(await process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).toEqual(expected);
  sqlite.run("UPDATE process3_measure_through_profile SET edge_start=0");
  const edited=await process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()));
  expect(edited.stepPayloads.at(-1)?.measure).toEqual({...fixture.stepPayloads.at(-1)!.measure,edgeStart:false});
  sqlite.run("UPDATE process3_measure_through_profile SET edge_start=2");
  await expect(process3dSnapshotFromSqliteDatabase(await importSqliteDatabase(sqlite.serialize()))).rejects.toThrow();
 }finally{sqlite.close();}
});


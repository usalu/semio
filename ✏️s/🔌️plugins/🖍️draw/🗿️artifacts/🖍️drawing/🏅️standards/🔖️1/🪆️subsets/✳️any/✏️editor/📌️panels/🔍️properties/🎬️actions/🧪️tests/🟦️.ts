import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import Ajv2020 from "ajv";
import fixture from "./🧫️fixtures/🔣️.json";
import schema from "../🧬️schema/🔣️.json";
import {drawingSelectionActionAvailable} from "../🟦️.ts";

test("inspector selection actions match neutral cases and independent relational eligibility",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema);for(const row of fixture.cases)expect(validate(row.selection)).toBe(true);
 expect(validate({...fixture.cases[0]!.selection,count:-1})).toBe(false);
 const db=new Database(":memory:");
 try{
  db.exec("CREATE TABLE rules(action TEXT PRIMARY KEY,minimum INTEGER,parent INTEGER,shape INTEGER,ungroup INTEGER,arrange INTEGER); INSERT INTO rules VALUES ('group',1,1,0,0,0),('ungroup',1,0,0,1,0),('toPath',1,0,1,0,0),('duplicate',1,1,0,0,0),('delete',1,1,0,0,0),('bringForward',1,1,0,0,0),('sendBackward',1,1,0,0,0),('bringToFront',1,1,0,0,0),('sendToBack',1,1,0,0,0),('alignLeft',2,0,0,0,1),('alignCenter',2,0,0,0,1),('alignRight',2,0,0,0,1),('alignTop',2,0,0,0,1),('alignMiddle',2,0,0,0,1),('alignBottom',2,0,0,0,1),('distributeHorizontal',3,0,0,0,1),('distributeVertical',3,0,0,0,1),('flipHorizontal',1,0,0,0,1),('flipVertical',1,0,0,0,1),('rotateLeft90',1,0,0,0,1),('rotateRight90',1,0,0,0,1),('lock',1,0,0,0,0),('hide',1,0,0,0,0),('invertSelection',0,0,0,0,0),('unlockAll',0,0,0,0,0),('showAll',0,0,0,0,0)");
  for(const row of fixture.cases){
   const selection=row.selection,actual=fixture.actions.filter(action=>drawingSelectionActionAvailable(selection,action)).sort();
   const reference=(db.query("SELECT action FROM rules WHERE (CASE WHEN arrange=1 THEN ?7 ELSE ?1 END)>=minimum AND (minimum=0 OR (?6=1 AND ?2=0)) AND (action<>'invertSelection' OR ?6=1) AND (arrange=0 OR ?8=1) AND (?3=1 OR parent=0) AND (?4=1 OR shape=0) AND (?5=1 OR ungroup=0) ORDER BY action").all(selection.count,Number(selection.locked),Number(selection.sameParent),Number(selection.convertibleShapes),Number(selection.ungroupableGroups),Number(selection.complete),selection.arrangementCount,Number(selection.arrangeable)) as {action:string}[]).map(item=>item.action);
   expect(actual).toEqual([...row.expected].sort());expect(actual).toEqual(reference);expect(drawingSelectionActionAvailable(selection,"unknown")).toBe(false);
  }
 }finally{db.close();}
});

test("path actions follow the neutral cases",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema);
 for(const row of fixture.pathCases){
  expect(validate(row.selection)).toBe(true);
  expect(fixture.pathActions.filter(action=>drawingSelectionActionAvailable(row.selection,action))).toEqual(row.expected);
 }
});

test("region actions follow the neutral cases",()=>{
 const validate=new Ajv2020({strict:true}).compile(schema),db=new Database(":memory:");
 try {
  const oracle=db.query("SELECT ?1=1 AND ?2=0 AND ?3=1 AND ?4=1 AND ?5>=2 AND ?6=1 AS eligible");
  for(const row of fixture.regionCases){
   expect(validate(row.selection)).toBe(true);
   const actual=fixture.regionActions.filter(action=>drawingSelectionActionAvailable(row.selection,action));
   expect(actual).toEqual(row.expected);
   const s=row.selection;const expected=(oracle.get(Number(s.complete),Number(s.locked),Number(s.arrangeable),Number(s.sameParent),s.count,Number(s.booleanCombinable)) as {eligible:number}).eligible===1;
   expect(actual.includes("combineBoolean")).toBe(expected);
  }
 } finally {db.close();}
});

import {expect,test} from "bun:test";
import {Database} from "bun:sqlite";
import fixture from "../🧫️fixtures/🧭️app-scopes.json";

type Ref=Readonly<{kind:"tool"|"utility"|"status";id?:string}>;
type Case=Readonly<{name:string;tools:readonly string[];ambientTools:readonly string[];utilities:readonly string[];interactions:readonly string[];panels:readonly Readonly<{id:string;bodyKey:string}>[];interactionOwners:readonly Readonly<{interactionId:string;owner:Ref}>[];panelSlots:readonly Readonly<{panelTabId:string;slot:Ref}>[];violations:readonly string[]}>;

const SQL=`
SELECT 'ambient-tool-collides' code, id subject FROM tool WHERE ambient=1 AND (id IN (SELECT id FROM tool WHERE ambient=0) OR id IN (SELECT id FROM utility))
UNION ALL SELECT 'interaction-owner-dangling', interaction_id FROM owner WHERE interaction_id NOT IN (SELECT id FROM interaction)
UNION ALL SELECT 'interaction-owner-tool-missing', ref FROM owner WHERE kind='tool' AND ref NOT IN (SELECT id FROM tool)
UNION ALL SELECT 'interaction-owner-utility-missing', ref FROM owner WHERE kind='utility' AND ref NOT IN (SELECT id FROM utility)
UNION ALL SELECT 'interaction-unowned', id FROM interaction WHERE (SELECT count(*) FROM owner WHERE interaction_id=interaction.id)=0
UNION ALL SELECT 'interaction-owner-duplicate', id FROM interaction WHERE (SELECT count(*) FROM owner WHERE interaction_id=interaction.id)>1
UNION ALL SELECT 'panel-slot-dangling', panel_id FROM slot WHERE panel_id NOT IN (SELECT id FROM panel)
UNION ALL SELECT 'panel-slot-tool-missing', ref FROM slot WHERE kind='tool' AND ref NOT IN (SELECT id FROM tool)
UNION ALL SELECT 'panel-unslotted', id FROM panel WHERE by_app=1 AND (SELECT count(*) FROM slot WHERE panel_id=panel.id)=0
UNION ALL SELECT 'panel-slot-duplicate', id FROM panel WHERE (SELECT count(*) FROM slot WHERE panel_id=panel.id)>1
UNION ALL SELECT 'ambient-tool-unused', id FROM tool WHERE ambient=1 AND id NOT IN (SELECT ref FROM owner WHERE kind='tool') AND id NOT IN (SELECT ref FROM slot WHERE kind='tool')
ORDER BY 1,2`;

/** 🧭️ Executes the neutral app-scope corpus against SQLite, an independent oracle of the Rust `AppDefinition::scope_violations`. */
test("every scope case reports the violations the shared fixture lists",()=>{
 const cases=fixture.cases as unknown as readonly Case[];
 expect(cases.length).toBeGreaterThanOrEqual(10);
 for(const row of cases){
  const db=new Database(":memory:");
  try{
   db.run("CREATE TABLE tool(id TEXT,ambient INTEGER); CREATE TABLE utility(id TEXT); CREATE TABLE interaction(id TEXT); CREATE TABLE panel(id TEXT,by_app INTEGER); CREATE TABLE owner(interaction_id TEXT,kind TEXT,ref TEXT); CREATE TABLE slot(panel_id TEXT,kind TEXT,ref TEXT)");
   for(const id of row.tools)db.run("INSERT INTO tool VALUES (?,0)",[id]);
   for(const id of row.ambientTools)db.run("INSERT INTO tool VALUES (?,1)",[id]);
   for(const id of row.utilities)db.run("INSERT INTO utility VALUES (?)",[id]);
   for(const id of row.interactions)db.run("INSERT INTO interaction VALUES (?)",[id]);
   for(const panel of row.panels)db.run("INSERT INTO panel VALUES (?,?)",[panel.id,panel.bodyKey.startsWith("framework.body.")?0:1]);
   for(const entry of row.interactionOwners)db.run("INSERT INTO owner VALUES (?,?,?)",[entry.interactionId,entry.owner.kind,entry.owner.id??""]);
   for(const entry of row.panelSlots)db.run("INSERT INTO slot VALUES (?,?,?)",[entry.panelTabId,entry.slot.kind,entry.slot.id??""]);
   const found=(db.query(SQL).all() as {code:string;subject:string}[]).map(entry=>`${entry.code}:${entry.subject}`);
   expect(found,row.name).toEqual([...row.violations].sort());
  }finally{db.close();}
 }
});

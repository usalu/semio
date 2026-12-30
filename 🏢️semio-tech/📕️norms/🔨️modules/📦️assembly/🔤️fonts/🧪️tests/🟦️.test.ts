import {Database} from "bun:sqlite";
import {expect,test} from "bun:test";
import {normsReleaseFontSourcesV1} from "../🟦️.ts";
import fixtures from "./🔣️.json" with {type:"json"};

for(const row of fixtures) test(row.name,()=>{
  const sources=row.owners.map((owner,index)=>({owner,destination:row.destinations[index]!,root:"global/"+index}));
  const font={owner:row.owner,path:"cut-fonts"};
  using database=new Database(":memory:");
  const oracle=database.query(`WITH sources AS (
    SELECT CAST(owners.key AS INTEGER) AS position, owners.value AS owner, destinations.value AS destination
    FROM json_each($owners) owners JOIN json_each($destinations) destinations ON owners.key=destinations.key
  ), mount AS (SELECT destination FROM sources WHERE owner='infinite:fonts')
  SELECT CASE WHEN $owner='infinite:fonts' AND (SELECT count(*) FROM mount)=1
    AND (SELECT count(*) FROM sources JOIN mount USING(destination))=1 THEN (
      SELECT json_group_array(root) FROM (
        SELECT CASE WHEN owner='infinite:fonts' THEN 'cut-fonts' ELSE 'global/' || position END AS root
        FROM sources ORDER BY position
      )
    ) ELSE 'null' END AS roots`);
  const result=oracle.get({$owners:JSON.stringify(row.owners),$destinations:JSON.stringify(row.destinations),$owner:row.owner}) as {roots:string};
  expect(JSON.parse(result.roots)).toEqual(row.roots);
  if(row.roots===null) expect(()=>normsReleaseFontSourcesV1(sources,font)).toThrow(/exactly one owned font mount/);
  else expect(normsReleaseFontSourcesV1(sources,font)).toEqual(sources.map((source,index)=>({...source,root:row.roots?.[index]})));
});

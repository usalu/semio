import pathlib,json,difflib
root=pathlib.Path.cwd()
base=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any"
paths={"wall":base/"🧬️schema/🏗️authoring/wall.ts","geometry":base/"🚪️io/geometry.ts"}
sources={name:path.read_text() for name,path in paths.items()}
edits={name:[] for name in paths}
def change(file,old,new):
 s=sources[file]
 assert s.count(old)==1, (file,old[:100],s.count(old))
 sources[file]=s.replace(old,new,1)
 edits[file].append([old,new])
change("geometry",'''  placement(value:IfcValue|undefined):IfcMatrix{return drainIfcIoSteps(this.placementSteps(value));}''','''  /** 🧭️ Validate placement chains against one immutable original source in bounded steps. */
  static *placementValiditySteps(snapshot:IfcSnapshot,values:readonly (IfcValue|undefined)[]):IfcIoSteps<boolean[]>{
    const graph=new IfcGeometryGraph(snapshot);
    for(let ordinal=0;ordinal<snapshot.entities.length;ordinal++){
      yield;const entity=snapshot.entities[ordinal]!;
      if(graph.#index.has(entity.id))return values.map(()=>false);
      graph.#index.set(entity.id,Object.freeze({entity,ordinal}));
      if(entity.name==="IFCGRID")for(let group=0;group<3;group++){
        const roster=entity.args[7+group];if(roster?.kind!=="aggregate")continue;
        for(const member of roster.value){yield;if(member.kind==="reference"){const rows=graph.#gridOwners.get(member.value),entry={grid:entity,group};if(rows)rows.push(entry);else graph.#gridOwners.set(member.value,[entry]);}}
      }
    }
    const result:boolean[]=[];
    for(const value of values){
      yield;
      try{const matrix=yield* graph.placementSteps(value);result.push(matrix.every(Number.isFinite)&&!!ifcMatrixOrientation(matrix));}
      catch(error){if(!(error instanceof IfcStepError))throw error;result.push(false);}
    }
    return result;
  }
  placement(value:IfcValue|undefined):IfcMatrix{return drainIfcIoSteps(this.placementSteps(value));}''')
change("wall",'''import { Ifc4GeometryGraph } from "../../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";''','''import { Ifc4GeometryGraph } from "../../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";
import { IfcGeometryGraph } from "../../🚪️io/geometry.ts";''')
change("wall",'''    if (retained.has(entity.name)) records.set(entity.id, entity);''','''    records.set(entity.id, entity);''')
start=sources["wall"].index('const retained = new Set(')
end=sources["wall"].index('\ntype WallTarget',start)
change("wall",sources["wall"][start:end],"")
change("wall",'''  const targets: WallTarget[] = [];
  for (const storey of storeys) {
    yield;''','''  const placements = yield* IfcGeometryGraph.placementValiditySteps(snapshot, storeys.map(storey => attribute(storey, "ObjectPlacement")));
  const targets: WallTarget[] = [];
  for (const [ordinal, storey] of storeys.entries()) {
    yield;
    if (!placements[ordinal]) continue;''')
change("wall",'''    if (containment && attribute(containment, "RelatedElements")?.kind !== "aggregate") continue;
    if (maximum''','''    if (containment) {
      const members = attribute(containment, "RelatedElements");
      if (members?.kind !== "aggregate" || !members.value.length) continue;
      const seen = new Set<bigint>();
      let valid = true;
      for (const member of members.value) {
        yield;
        const id = reference(member), entity = id === undefined ? undefined : records.get(id);
        if (id === undefined || seen.has(id) || !entity || !ifcIsSubtype(entity.name, "IFCPRODUCT")) { valid = false; break; }
        seen.add(id);
      }
      if (!valid) continue;
    }
    if (maximum''')
ticket=pathlib.Path(__file__).parent
(ticket/"ifc-multistorey-guard-edits.json").write_text(json.dumps(edits,ensure_ascii=False))
(ticket/"ifc-multistorey-guard.patch").write_text("".join("".join(difflib.unified_diff(paths[n].read_text().splitlines(True),sources[n].splitlines(True),fromfile=str(paths[n].relative_to(root)),tofile=str(paths[n].relative_to(root)))) for n in paths))

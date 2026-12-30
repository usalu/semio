import pathlib, difflib, json
root=pathlib.Path.cwd()
ticket=pathlib.Path(__file__).parent
path=root/"✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧬️schema/🏗️authoring/wall.ts"
source=path.read_text()
edits=[]
def change(old,new):
 global source
 assert source.count(old)==1, old[:100]
 source=source.replace(old,new,1)
 edits.append([old,new])
change('import type { IfcIoSteps } from "../../🚪️io/control.ts";', '''import type { IfcIoSteps } from "../../🚪️io/control.ts";
import { LengthUnitWork } from "../../../../../../📐️geometry/📏️units/🟦️.ts";
import { Ifc4GeometryGraph } from "../../../../../4️⃣4/🪆️subsets/✳️any/🧬️schema/📐️geometry/📖️reader/🟦️.ts";''')
change('  containmentGuid?: string;\n}', '  containmentGuid?: string;\n  storeyId?: bigint;\n}')
change('type WallTarget = { placement: bigint; context: bigint; storey: bigint; containment?: IfcEntity; nextId: bigint };','''type WallTarget = { placement: bigint; context: bigint; storey: bigint; name: string | undefined; containment?: IfcEntity; nextId: bigint; metresPerUnit: number };''')
change('function* wallTarget(snapshot: IfcSnapshot, newGuids?: ReadonlySet<string>): IfcIoSteps<WallTarget | undefined> {','function* wallTargets(snapshot: IfcSnapshot, newGuids?: ReadonlySet<string>): IfcIoSteps<WallTarget[]> {')
change('  if (!isIfc4x3(snapshot) || !snapshot.entities.length) return;','  if (!isIfc4x3(snapshot) || !snapshot.entities.length) return [];')
change('  let project: IfcEntity | undefined, storey: IfcEntity | undefined, maximum = 0n;','  let project: IfcEntity | undefined, maximum = 0n;\n  const storeys: IfcEntity[] = [];')
change('      if (project) return;','      if (project) return [];')
change('''      if (storey) return;
      storey = entity;''','''      storeys.push(entity);''')
change('  if (!project || !storey) return;','  if (!project || !storeys.length) return [];')
change('''  const placement = linked(attribute(storey, "ObjectPlacement"));
  if (placement?.name !== "IFCLOCALPLACEMENT") return;

''','')
change('''  const assignment = linked(attribute(project, "UnitsInContext"));
  const units = assignment && attribute(assignment, "Units");
  if (contexts?.kind !== "aggregate" || assignment?.name !== "IFCUNITASSIGNMENT" || units?.kind !== "aggregate") return;
  let context: IfcEntity | undefined, lengthUnit: IfcEntity | undefined;''','''  if (contexts?.kind !== "aggregate") return [];
  let context: IfcEntity | undefined;''')
change('    if (context) return;','    if (context) return [];')
start=source.index('  for (const candidate of units.value) {')
end=source.index('  const parents = new Map',start)
change(source[start:end],'''  if (!context) return [];
  const graph = new Ifc4GeometryGraph(snapshot), unitWork = new LengthUnitWork(project.id, 0n);
  let result = unitWork.advance(graph, 0n, 1);
  while (result.status === "pending") { yield; result = unitWork.advance(graph, 0n, 1); }
  while (!unitWork.close(1)) yield;
  if (result.status !== "resolved") return [];
  const metresPerUnit = result.metresPerUnit;

''')
start=source.index('  let parent = parents.get(storey.id);')
end=source.index('\n}\n\n/** 🗺️ Find one unambiguous',start)
change(source[start:end],'''  const byStorey = new Map<bigint, IfcEntity[]>();
  for (const relation of containments) {
    yield;
    const id = reference(attribute(relation, "RelatingStructure"));
    if (id === undefined) continue;
    const rows = byStorey.get(id);
    if (rows) rows.push(relation); else byStorey.set(id, [relation]);
  }
  const targets: WallTarget[] = [];
  for (const storey of storeys) {
    yield;
    const placement = linked(attribute(storey, "ObjectPlacement"));
    if (placement?.name !== "IFCLOCALPLACEMENT") continue;
    let parent = parents.get(storey.id);
    const visited = new Set<bigint>([storey.id]);
    while (parent != null && parent !== project.id) {
      yield;
      if (visited.has(parent)) { parent = null; break; }
      visited.add(parent);
      parent = parents.get(parent);
    }
    if (parent !== project.id) continue;
    const relations = byStorey.get(storey.id) ?? [];
    if (relations.length > 1) continue;
    const containment = relations[0];
    if (containment && attribute(containment, "RelatedElements")?.kind !== "aggregate") continue;
    if (maximum + (containment ? 11n : 12n) > lastId) continue;
    const nameValue = attribute(storey, "Name");
    targets.push({ placement: placement.id, context: context.id, storey: storey.id, name: nameValue?.kind === "string" ? nameValue.value : undefined, containment, nextId: maximum + 1n, metresPerUnit });
  }
  return targets;''')
change('''/** 🗺️ Find one unambiguous metre storey that can receive authored walls. */
export function* canAuthorIfc4x3WallSteps(snapshot: IfcSnapshot): IfcIoSteps<boolean> {
  if (snapshot.entities.length === 0) return isIfc4x3(snapshot);
  return !!(yield* wallTarget(snapshot));
}''','''/** 🗺️ List eligible storeys without inventing a default destination. */
export function* listIfc4x3PrismStoreysSteps(snapshot: IfcSnapshot): IfcIoSteps<readonly { id: bigint; name: string | undefined }[]> {
  return (yield* wallTargets(snapshot)).map(target => ({ id: target.storey, name: target.name }));
}

/** 🗺️ Find whether the document can receive authored prisms. */
export function* canAuthorIfc4x3WallSteps(snapshot: IfcSnapshot): IfcIoSteps<boolean> {
  if (snapshot.entities.length === 0) return isIfc4x3(snapshot);
  return (yield* wallTargets(snapshot)).length > 0;
}''')
change('''  const hasContainmentGuid = Object.hasOwn(input, "containmentGuid");
  if (!plain(input, ["name", "length", "thickness", "height", "position", "guid", ...(hasContainmentGuid ? ["containmentGuid"] : []), ...(Object.hasOwn(input, "kind") ? ["kind"] : [])]) ||''','''  const hasContainmentGuid = Object.hasOwn(input, "containmentGuid"), hasStoreyId = Object.hasOwn(input, "storeyId");
  if (!plain(input, ["name", "length", "thickness", "height", "position", "guid", ...(hasContainmentGuid ? ["containmentGuid"] : []), ...(hasStoreyId ? ["storeyId"] : []), ...(Object.hasOwn(input, "kind") ? ["kind"] : [])]) ||
      (hasStoreyId && (typeof input.storeyId !== "bigint" || input.storeyId < 1n)) ||''')
change('''  const wallInput = { ...input, position: { ...input.position } };
  const target = yield* wallTarget(snapshot, new Set(containmentGuid ? [wallInput.guid, containmentGuid] : [wallInput.guid]));
  if (!target) throw Error("wall.unsupported-storey");

  const { add, added }''','''  const targets = yield* wallTargets(snapshot, new Set(containmentGuid ? [input.guid, containmentGuid] : [input.guid]));
  const target = hasStoreyId ? targets.find(candidate => candidate.storey === input.storeyId) : targets.length === 1 ? targets[0] : undefined;
  if (!target) throw Error("wall.unsupported-storey");
  const sourceUnit = (value: number) => {
    const converted = value / target.metresPerUnit;
    if (!Number.isFinite(converted) || (value !== 0 && converted === 0)) throw Error("wall.unit-conversion");
    return converted;
  };
  const wallInput = { ...input, length: sourceUnit(input.length), thickness: sourceUnit(input.thickness), height: sourceUnit(input.height),
    position: { x: sourceUnit(input.position.x), y: sourceUnit(input.position.y) } };

  const { add, added }''')
original=path.read_text()
(ticket/"ifc-multistorey-wall.patch").write_text("".join(difflib.unified_diff(original.splitlines(True),source.splitlines(True),fromfile=str(path.relative_to(root)),tofile=str(path.relative_to(root)))))
(ticket/"ifc-multistorey-wall-edits.json").write_text(json.dumps(edits,ensure_ascii=False))

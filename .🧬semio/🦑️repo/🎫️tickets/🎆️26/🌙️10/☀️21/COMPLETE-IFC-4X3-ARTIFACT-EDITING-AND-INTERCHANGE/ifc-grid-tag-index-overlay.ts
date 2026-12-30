import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {dirname,resolve} from "node:path";
import {plugin} from "bun";
const file=resolve("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🧪️prototype/grid-axis-tags.ts");
export function source(input:string):string {
 const before=`import { IfcGeometryGraph } from "../🚪️io/geometry.ts";`;
 if(input.split(before).length!==2)throw Error("grid index import");
 input=input.replace(before,`import { captureIfcExchangeGraph } from "../🚪️io/exchange-source.ts";`);
 input=input.replace(`import type { IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";`,`import type { IfcEntity, IfcSnapshot } from "../🧬️schema/📸️snapshot/🟦️.ts";`);
 const start=input.indexOf("export async function inspectGridAxisTags("),end=input.indexOf("/** 📝 Produce an exact native tag mutation",start);
 if(start<0||end<0)throw Error("grid index scope");
 const replacement=`export async function inspectGridAxisTags(snapshot: IfcSnapshot, gridId: bigint, source: IfcIoControl): Promise<GridAxisTag[]> {
  const scope = captureIfcIoControlScope(captureIfcGeometryControl(source)), control = scope.control;
  return scope.run(async () => {
    const {artifact} = await captureIfcExchangeGraph(snapshot, control);
    if (!artifact) return [];
    const entities = artifact.entities, batch = control.batchSize!;
    let grid: IfcEntity | undefined;
    for (let i = 0; i < entities.length; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-find", i, entities.length);
      if (entities[i]!.id === gridId) { grid = entities[i]; break; }
    }
    if (grid?.name !== "IFCGRID" || grid.complex?.length) return [];
    const requested: {id: bigint; direction: "U" | "V" | "W"}[] = [], seen = new Set<bigint>();
    let visited = 0;
    for (const [direction, name] of axisGroups) {
      const group = declaredField(grid,name).value;
      if (direction === "W" && group?.kind === "unset") continue;
      if (group?.kind !== "aggregate" || !group.value.length) return [];
      for (const ref of group.value) {
        if (visited++ % batch === 0) await ifcCheckpoint(control, "grid-axis-roster", visited-1, 0);
        if (ref.kind !== "reference" || seen.has(ref.value)) return [];
        requested.push({id:ref.value,direction}); seen.add(ref.value);
      }
    }
    const axes = new Map<bigint,IfcEntity>(), owners = new Map<bigint,{grid:bigint;count:number}>();
    for (let i = 0; i < entities.length; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-owners", i, entities.length);
      const entity = entities[i]!;
      if (seen.has(entity.id)) axes.set(entity.id,entity);
      if (entity.name !== "IFCGRID") continue;
      for (let group = 0; group < 3; group++) {
        const roster = entity.args[7 + group];
        if (roster?.kind !== "aggregate") continue;
        for (let n = 0; n < roster.value.length; n++) {
          if (n % batch === 0) await ifcCheckpoint(control, "index-grid-axes", n, roster.value.length);
          const ref = roster.value[n];
          if (ref?.kind !== "reference" || !seen.has(ref.value)) continue;
          const owner = owners.get(ref.value);
          if (owner) owner.count++; else owners.set(ref.value,{grid:entity.id,count:1});
        }
      }
    }
    const result:GridAxisTag[] = [], curves = new Set<bigint>();
    for (const item of requested) {
      if (result.length % batch === 0) await ifcCheckpoint(control, "grid-axis-roster", result.length, requested.length);
      const axis = axes.get(item.id);
      if (axis?.name !== "IFCGRIDAXIS" || axis.complex?.length || axis.args.length !== 3) return [];
      const tag = declaredField(axis,"AXISTAG"), curve = declaredField(axis,"AXISCURVE").value;
      const sense = declaredField(axis,"SAMESENSE").value;
      if (!tag.domain || (tag.value?.kind !== "unset" && tag.value?.kind !== "string") ||
          curve?.kind !== "reference" || sense?.kind !== "enum" || (sense.value !== "T" && sense.value !== "F")) return [];
      const owner = owners.get(axis.id), editable = owner?.grid === grid.id && owner.count === 1;
      curves.add(curve.value);
      result.push({grid:grid.id, axis:axis.id, curve:curve.value, direction:item.direction, index:tag.index, tag:tag.value.kind==="string"?tag.value.value:undefined, domain:tag.domain, editable, optional:ifcAttributeDeclarations(axis.name)?.[tag.index]?.optional===true});
    }
    for (let i = 0; i < entities.length && curves.size; i++) {
      if (i % batch === 0) await ifcCheckpoint(control, "grid-tag-curves", i, entities.length);
      curves.delete(entities[i]!.id);
    }
    if (curves.size) return [];
    await ifcCheckpoint(control, "grid-axis-roster", visited, visited);
    return result;
  });
}

`;
 return input.slice(0,start)+replacement+input.slice(end);
}
export function register(){const raw=readFileSync(file,"utf8");if(createHash("sha256").update(raw).digest("hex")!=="24d6ae4e8336dc6ff5ad30dea58e905bd826f63c0b029db6baf775c918826e2f")throw Error("grid tag index preimage");const contents=source(raw);plugin({name:"grid-tag-index-shadow",setup(build){build.onLoad({filter:/grid-axis-tags[.]ts$/},({path})=>path===file?{contents,loader:"ts",resolveDir:dirname(path)}:undefined)}})}

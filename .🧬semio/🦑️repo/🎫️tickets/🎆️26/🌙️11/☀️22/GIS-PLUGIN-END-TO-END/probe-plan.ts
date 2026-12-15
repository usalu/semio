import * as owner from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🟦️.ts";
import fixture from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🔌️nx/📦️graph/🧪️tests/🔣️.json";
const row=fixture.currentMaintenanceObservations[0]!;
const plan=(owner as any).readNxGraphCurrentMaintenanceIntentV1(row.root,row.intent);
console.log(JSON.stringify(plan.targets.map((t:any)=>[t.role,t.directory,t.root]),null,1));
console.log(row.root, JSON.stringify(row.intent).slice(0,600));

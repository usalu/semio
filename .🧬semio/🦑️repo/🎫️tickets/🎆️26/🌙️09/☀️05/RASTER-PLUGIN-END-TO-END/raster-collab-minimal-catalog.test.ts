import { rasterCollabCatalogSelection, withRasterCollabHost } from "./raster-collab-owned-host.ts";
import { expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { trustedBootstrapSelectPackages, trustedBootstrapPreflightSelectionV1, trustedBootstrapPreflightDescriptorsV1, trustedBootstrapCommittedClaimsV1, trustedBootstrapDescriptorKindsV1, trustedBootstrapProfileIdV1 } from "../../../../../../../🌎️hub/🏗️bootstrap/🧾️provenance/🧭️bootstrap-selection/🟦️.ts";
import { LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES } from "../../../../../../../🌎️hub/🚀️local-bootstrap/🏃️execution/🟦️.ts";

test("minimal Raster collaboration catalog passes trusted descriptor preflights", () => {
 const root=process.cwd(), selection=rasterCollabCatalogSelection();
 expect(selection.map(x=>x.pluginId)).toEqual(["stdio","gis","raster","space"]);
 expect(trustedBootstrapProfileIdV1(selection)).toBe("local-stdio-gis-raster-space-open-v1");
 expect(()=>trustedBootstrapPreflightSelectionV1(root,selection)).not.toThrow();
 expect(()=>trustedBootstrapPreflightDescriptorsV1(root,selection)).not.toThrow();
 expect(trustedBootstrapCommittedClaimsV1(root,selection).map(x=>x.claims.directDependencies)).toEqual([[],[{pluginId:"stdio",version:"=0.1.0"}],[],[]]);
 expect(()=>trustedBootstrapPreflightDescriptorsV1(root,trustedBootstrapSelectPackages("gis,raster,space"))).toThrow("stdio");
 const registry=JSON.parse(readFileSync(join(root,"✏️s/🧑‍💻dev/🧩️catalog/🤖️generated/🔌️plugins.json"),"utf8"));
 const descriptor=(id:string)=>{const entry=registry.find((x:any)=>x.pluginId===id);return JSON.parse(readFileSync(join(root,entry.cratePath,"..","..","🔣️.json"),"utf8"));};
 const raster=descriptor("raster"),space=descriptor("space");
 expect(trustedBootstrapDescriptorKindsV1(raster).some(x=>x.id==="2d.raster"&&x.schema==="raster.document")).toBe(true);
 expect(space.manifest.apps.some((x:any)=>x.id==="s.space.home@1/*#editor")).toBe(true);
 expect(space.manifest.apps.some((x:any)=>x.id==="s.space.space@1/*#editor")).toBe(true);
 const broad=trustedBootstrapSelectPackages(LOCAL_HUB_DEVELOPMENT_CATALOG_PACKAGES.replace(/,space$/ ,",raster,space"));
 expect(broad.length).toBe(10); expect(broad.filter(x=>!selection.some(y=>y.pluginId===x.pluginId)).length).toBe(6);
});

test("host refuses a forged invocation before materializing any catalog", () => {
 expect(()=>withRasterCollabHost({} as never,{} as never,"missing",async()=>{})).toThrow();
});

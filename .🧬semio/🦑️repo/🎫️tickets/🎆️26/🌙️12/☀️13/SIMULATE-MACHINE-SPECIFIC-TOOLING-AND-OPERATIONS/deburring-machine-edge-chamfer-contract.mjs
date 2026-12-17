const f=await Bun.file(new URL("./deburring-machine-edge-chamfer.json",import.meta.url)).json();
export const tool=Object.keys(f.tool);
export const arrays=Object.fromEntries(["datum","outwardAxis","supportMin","supportMax","travelMin","travelMax"].map(k=>[k,3]));
export const signed=new Set(Object.keys(arrays));
export const booleans=new Set(["locked","guarded","extractionConfirmed"]);
export const authored=[...signed,...booleans], fields=[...tool,...authored];
export const snake=s=>s.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
export const paramUnit=k=>({minimumTilt:"Angle",maximumTilt:"Angle",feedSpeed:"Speed",spindleHz:"Frequency"})[k]??"Length";
export const bounded={
    chamferWidth:{minimum:.0005,maximum:.005},chamferDepth:{minimum:.0005,maximum:.005},edgeLength:{minimum:.02,maximum:1},
    feedSpeed:{minimum:.001,maximum:.040},minimumTilt:{exclusiveMinimum:0,exclusiveMaximum:Math.PI/2},
    maximumTilt:{exclusiveMinimum:0,exclusiveMaximum:Math.PI/2},
};
export const orientedAxes=[[-1,0,0],[1,0,0],[0,-1,0],[0,1,0]];
export const measure={measure:"deburringMachineEdgeChamfer",...f.tool,datum:f.datum,outwardAxis:[0,-1,0],
    supportMin:f.fixture.support[0],supportMax:f.fixture.support[1],travelMin:f.fixture.travel[0],travelMax:f.fixture.travel[1],
    locked:true,guarded:true,extractionConfirmed:true};
export const recipe={recipe:"deburringMachineEdgeChamfer",...Object.fromEntries(tool.map(k=>[k,k]))};

const sample=await Bun.file(new URL("./finishing-booth-spray-fan.json",import.meta.url)).json();
export const tool=Object.keys(sample.settings);
export const arrays={bodySize:3,cupSize:3,datum:3,supportMin:3,supportMax:3,boothMin:3,boothMax:3};
export const signed=new Set(["datum","supportMin","supportMax","boothMin","boothMax"]);
export const booleans=new Set(["ventilated","maskConfirmed","surfaceClean"]);
export const authored=[...signed,"secondsSincePriorCoat",...booleans];
export const fields=[...tool,...authored];
export const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
export const paramUnit=key=>({recoatTime:"Duration",surfaceGrit:"Count",fanAngle:"Angle",gunSpeed:"Speed"})[key]??"Length";
export const bounded={
  width:{minimum:.1,maximum:2},depth:{minimum:.1,maximum:2},film:{minimum:.00002,maximum:.00025},
  recoatTime:{minimum:1800,maximum:86400},surfaceGrit:{minimum:100,maximum:400,integer:true},
  fanAngle:{exclusiveMinimum:0,exclusiveMaximum:Math.PI},
  secondsSincePriorCoat:{minimum:0},
};
export const paramId={width:"sprayWidth",depth:"sprayDepth",film:"filmThickness"};
const [supportMin,supportMax]=sample.setup.support;
const [boothMin,boothMax]=sample.setup.booth;
export const measure={measure:"finishingBoothSprayFan",...sample.settings,datum:sample.datum,supportMin,supportMax,boothMin,boothMax,
    secondsSincePriorCoat:sample.setup.secondsSincePriorCoat,ventilated:true,maskConfirmed:true,surfaceClean:true};
export const recipe={recipe:"finishingBoothSprayFan",...Object.fromEntries(tool.map(k=>[k,arrays[k]?["X","Y","Z"].map(axis=>k+axis):paramId[k]??k]))};

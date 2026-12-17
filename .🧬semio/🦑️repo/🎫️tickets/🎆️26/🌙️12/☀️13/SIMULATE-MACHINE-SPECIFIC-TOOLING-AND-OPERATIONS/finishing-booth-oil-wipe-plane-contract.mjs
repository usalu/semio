const fixture=await Bun.file(new URL("./finishing-booth-oil-wipe-plane.json",import.meta.url)).json();
export const tool=Object.keys(fixture.settings);
export const arrays={datum:3, supportMin:3, supportMax:3};
export const signed=new Set(Object.keys(arrays));
export const booleans=new Set(["dry","dustFree","ventilation"]);
export const authored=[...signed,...booleans];
export const fields=[...tool,...authored];
export const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
export const paramUnit=key=>["wipeTime","cureTime"].includes(key)?"Duration":key==="surfaceGrit"?"Count":"Length";
export const bounded={
  width:{minimum:0.1,maximum:2},
  depth:{minimum:0.1,maximum:2},
  film:{minimum:0.000005,maximum:0.00005},
  wipeTime:{minimum:60,maximum:1200},
  cureTime:{minimum:14400,maximum:259200},
  surfaceGrit:{minimum:80,maximum:400,integer:true},
};
const [supportMin,supportMax]=fixture.setup.support;
export const measure={measure:"finishingBoothOilWipe",...fixture.settings,datum:fixture.datum,supportMin,supportMax,
  dry:fixture.setup.dry,dustFree:fixture.setup.dustFree,ventilation:fixture.setup.ventilation};
export const recipe={recipe:"finishingBoothOilWipe",...Object.fromEntries(tool.map(k=>[k,k]))};

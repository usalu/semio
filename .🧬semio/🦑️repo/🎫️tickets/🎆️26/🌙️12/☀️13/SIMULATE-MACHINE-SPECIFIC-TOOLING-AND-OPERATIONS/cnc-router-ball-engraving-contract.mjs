const data=await Bun.file(new URL("./cnc-router-ball-engraving.json",import.meta.url)).json();
export const settings={...data.ball,...data.machine};
export const tool=Object.keys(settings);
export const arrays={hoodSize:3,hoodOffset:3,datum:3,axis:3,bedMin:3,bedMax:3,cupOne:2,cupTwo:2,cupThree:2};
export const signed=new Set(["hoodOffset","datum","axis","bedMin","bedMax","cupOne","cupTwo","cupThree"]);
export const booleans=new Set(["vacuumConfirmed","extractionConfirmed"]);
export const authored=["datum","axis","bedMin","bedMax","cupOne","cupTwo","cupThree",...booleans];
export const fields=[...tool,...authored];
export const snake=key=>key.replace(/[A-Z]/g,c=>"_"+c.toLowerCase());
export const paramUnit=()=> "Length";
const [bedMin,bedMax]=data.support.bed;
const [cupOne,cupTwo,cupThree]=data.support.cups;
export const measure={measure:"cncRouterBallEngraving",...settings,datum:data.datum,axis:data.axis,bedMin,bedMax,cupOne,cupTwo,cupThree,
    vacuumConfirmed:true,extractionConfirmed:true};
export const paramId={radius:"ballRadius",depth:"engraveDepth"};
export const recipe={recipe:"cncRouterBallEngraving",...Object.fromEntries(tool.map(k=>[k,arrays[k]?["X","Y","Z"].slice(0,arrays[k]).map(x=>k+x):paramId[k]??k]))};

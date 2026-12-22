/** 🛂 Admits selected managed package directories alongside existing Vite roots. */
export function frameworkOsViteServeAllowV1(roots:readonly string[],deliveries:readonly Readonly<{root:string}>[],flow?:Readonly<{kind:"source"}|{kind:"publication";root:string}>):string[]{return [...roots,...deliveries.map(row=>row.root),...(flow?.kind==="publication"?[flow.root]:[])];}

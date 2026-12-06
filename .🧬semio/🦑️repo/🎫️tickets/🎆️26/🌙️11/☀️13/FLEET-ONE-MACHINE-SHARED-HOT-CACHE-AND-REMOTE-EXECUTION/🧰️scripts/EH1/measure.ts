const base=process.argv[2]!;
const {awaitHealthyTreeV1}=await import(base+"/🟦️.ts");
const {waitForHealthyTreeV1}=await import(base+"/⏳️wait/🟦️.ts");
const lane=(files:string[],since:number,at:number)=>({version:1,origin:"m1",atMs:at,status:"broken",lanes:[{lane:"typescript",status:"broken",atMs:at,sinceMs:since,agent:"H1",files,diagnostics:[],reason:""}]});
const scope={version:1,proof:"named-tests",lanes:{typescript:{files:["m/x/t.ts"],directories:["m/x"]}}};
async function run(label:string,go:()=>Promise<string>){const t=Date.now();const r=await go();console.log(label.padEnd(58),r.padEnd(9),((Date.now()-t)/1000).toFixed(2)+" s");}
// simulated clock: sleeps advance a virtual clock, so 120 s is measured without waiting
let clock=Date.now();const fake={now:()=>clock,sleep:async(ms:number)=>{clock+=ms;},say:()=>{},languages:["en"]};
const virt=async(label:string,go:()=>Promise<string>)=>{const t=clock;const r=await go();console.log(label.padEnd(58),r.padEnd(9),((clock-t)/1000).toFixed(1)+" s (virtual)");};
const quiet=async()=>[lane(["m/x/t.ts"],clock-300_000,clock)];
await virt("A quiet broken tree, reachable file   [fixed timer]",()=>awaitHealthyTreeV1({...fake,read:quiet}));
await virt("A quiet broken tree, reachable file   [settle]",()=>awaitHealthyTreeV1({...fake,read:quiet,written:(w=>()=>w)(clock-120_000)}));
await virt("B peer editing reachable file 20 s ago [fixed timer]",()=>awaitHealthyTreeV1({...fake,read:quiet}));
await virt("B peer editing reachable file 20 s ago [settle]",()=>awaitHealthyTreeV1({...fake,read:quiet,written:(w=>()=>w)(clock-20_000)}));
const other=async()=>[lane(["other/z.ts"],clock-1000,clock)];
await virt("C peer editing UNRELATED file, no proof [fixed timer]",()=>awaitHealthyTreeV1({...fake,read:other}));
await virt("C peer editing UNRELATED file, proof   [settle]",()=>waitForHealthyTreeV1({...fake,root:"/r",operation:"test-file",paths:["m/x/u.ts"],environment:{},read:other,scope,written:()=>clock}));
await run("D real clock, quiet reachable break [settle]",()=>waitForHealthyTreeV1({root:"/r",operation:"test-file",paths:["m/x/u.ts"],environment:{},read:async()=>[lane(["m/x/t.ts"],Date.now()-300_000,Date.now())],scope,written:()=>Date.now()-120_000,languages:["en"],say:()=>{}}));

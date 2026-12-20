import {readFileSync} from "node:fs";

Bun.plugin({
 name:"green-contract-predecessor",
 setup(build){
  build.onLoad({filter:/🟢️green[\\/]🟦️\.ts$/u},({path})=>{
   const current=readFileSync(path,"utf8");
   const start=current.indexOf("export async function recordGreenContractsV1(");
   const next=current.indexOf("\n\n/** 🧾️ Joins the retained frontend",start);
   const end=next>=0?next:current.indexOf("\n\n/** 📖️",start);
   if(start<0||end<0||!current.slice(start,end).includes("observePhysicalFileV1"))throw Error("Bounded verifier body required");
   const prior=`export async function recordGreenContractsV1(options:Readonly<{root:string;binary:string}>):Promise<boolean>{
 try{
  const bytes=readFileSync(options.binary),contracts=greenContractsV1(options.root,bytes);
  if(contracts===undefined)return false;
  await writeGreenContractsRecordV1(options.binary,createHash("sha256").update(bytes).digest("hex"),contracts);
  return true;
 }catch{return false;}
}`;
   console.log("Green test loaded the previous verifier");
   return {contents:current.slice(0,start)+prior+current.slice(end),loader:"ts"};
  });
 },
});

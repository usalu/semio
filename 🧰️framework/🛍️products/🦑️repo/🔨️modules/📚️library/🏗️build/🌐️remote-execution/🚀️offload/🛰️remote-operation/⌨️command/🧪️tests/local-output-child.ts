import fixture from "./local-output.json" with {type:"json"};

const row=fixture.cases[Number(process.argv[2])];
if(!row)throw Error("missing stream fixture");
const write=(stream:NodeJS.WriteStream,bytes:Buffer)=>new Promise<void>((resolve,reject)=>{
 stream.write(bytes,error=>error?reject(error):resolve());
});
for(const name of ["stdout","stderr"] as const){
 for(const fragment of row[name]){
  const {chunk,repeat}=fragment;
  const splitAt="splitAt" in fragment?fragment.splitAt:undefined;
  const bytes=Buffer.from(chunk.repeat(repeat));
  if(splitAt!==undefined){
   await write(process[name],bytes.subarray(0,splitAt));
   await Bun.sleep(5);
  }
  await write(process[name],bytes.subarray(splitAt??0));
 }
}
if(process.argv[3]==="hold")await Bun.sleep(10000);
process.exitCode=row.exitCode;

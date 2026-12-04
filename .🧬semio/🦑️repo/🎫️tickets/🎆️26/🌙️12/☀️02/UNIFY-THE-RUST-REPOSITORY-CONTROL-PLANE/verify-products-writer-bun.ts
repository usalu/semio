import {Database} from "bun:sqlite";
import {mkdtemp,rm} from "node:fs/promises";
import {join} from "node:path";

const [python,observer,generated]=process.argv.slice(2);
const root=await mkdtemp(join(generated,"products-bun-writer-"));
try{
 const path=join(root,"writer.sqlite"),db=new Database(path,{create:true,strict:true});
 try {
  db.exec("PRAGMA journal_mode=delete; CREATE TABLE state(x)");
  const probe=(state:string)=>{
   const child=Bun.spawnSync([python,observer,path],{stdout:"pipe",stderr:"pipe",timeout:5000});
   if(child.exitCode!==0)throw Error(child.stderr.toString());
   return {state,...JSON.parse(child.stdout.toString())};
  };
  const observations=[probe("idle")];
  for(const [state,mode] of [["shared","BEGIN"],["reserved","BEGIN IMMEDIATE"],["exclusive","BEGIN EXCLUSIVE"]]){
   db.exec(mode);
   db.query("SELECT * FROM state").all();
   observations.push(probe(state));
   db.exec("ROLLBACK");
  }
  observations.push(probe("released"));
  const exclusive=observations[3];
  if(exclusive.parent!==process.pid||exclusive.pid!==process.pid||exclusive.start!==1073741824||
     exclusive.length!==512||observations.some((row,index)=>index!==3&&row.pid===process.pid))
   throw Error(JSON.stringify(observations));
  console.log(JSON.stringify(observations));
 }finally{db.close();}
}finally{await rm(root,{recursive:true,force:true});}

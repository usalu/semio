/** 🔒️ Reconciles only the natural-publication local dependency in existing Cargo locks. */
import {readFileSync,writeFileSync,lstatSync} from "node:fs";
import {Database} from "bun:sqlite";

export function reconcile(text:string):string {
 const parsed=Bun.TOML.parse(text) as any,rows=parsed.package.filter((x:any)=>x.name==="semio-plugin-instance-natural-publication"),owners=parsed.package.filter((x:any)=>x.name==="semio-plugin-document-media");
 if(rows.length!==1||owners.length!==1||rows[0].source||owners[0].source||!Array.isArray(rows[0].dependencies))throw Error("Exact unique path packages required");
 if(rows[0].dependencies.includes("semio-plugin-document-media"))return text;
 const chunks=text.split("[[package]]"),matches=chunks.map((chunk,index)=>({chunk,index})).filter(row=>/^\s*name = "semio-plugin-instance-natural-publication"\s*$/m.test(row.chunk));
 if(matches.length!==1)throw Error("Exact package stanza required");
 const {chunk,index}=matches[0]!,before=' "semio-plugin-decl-media",\n',after=before+' "semio-plugin-document-media",\n';
 if(chunk.split(before).length!==2||chunk.includes('"semio-plugin-document-media"'))throw Error("Canonical dependency insertion point required");
 chunks[index]=chunk.replace(before,after);
 const updated=chunks.join("[[package]]"),actual=(Bun.TOML.parse(updated) as any).package.find((x:any)=>x.name==="semio-plugin-instance-natural-publication").dependencies,expected=[...rows[0].dependencies,"semio-plugin-document-media"].sort();
 if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error("Sorted canonical dependency required");
 return updated;
}

if(import.meta.main){
 const scan=Bun.spawnSync([Bun.which("rg")!,"-l","--glob","Cargo.lock","--hidden",'name = "semio-plugin-instance-natural-publication"',"."],{stdout:"pipe",stderr:"pipe"});
 if(scan.exitCode!==0)throw Error(new TextDecoder().decode(scan.stderr));
 const paths=new TextDecoder().decode(scan.stdout).trim().split("\n"),planned:{path:string;before:string;after:string;dev:bigint;ino:bigint;mtimeNs:bigint;size:bigint}[]=[];
 for(const path of paths){const info=lstatSync(path,{bigint:true});if(!info.isFile()||info.isSymbolicLink()||info.nlink!==1n)throw Error("Regular single-link lock required: "+path);const before=readFileSync(path,"utf8"),after=reconcile(before);if(before!==after)planned.push({path,before,after,dev:info.dev,ino:info.ino,mtimeNs:info.mtimeNs,size:info.size});}
 const db=new Database(":memory:");try{for(const row of planned){const old=(Bun.TOML.parse(row.before) as any).package.find((p:any)=>p.name==="semio-plugin-instance-natural-publication").dependencies,newer=(Bun.TOML.parse(row.after) as any).package.find((p:any)=>p.name==="semio-plugin-instance-natural-publication").dependencies;const difference=db.query("select count(*) n from (select value from json_each(?1) except select value from json_each(?2))").get(JSON.stringify(newer),JSON.stringify(old)) as {n:number};if(difference.n!==1)throw Error("Expected exactly one added dependency");}}finally{db.close();}
 for(const row of planned){const info=lstatSync(row.path,{bigint:true});if(info.dev!==row.dev||info.ino!==row.ino||info.mtimeNs!==row.mtimeNs||info.size!==row.size||readFileSync(row.path,"utf8")!==row.before)throw Error("Concurrent change refused: "+row.path);writeFileSync(row.path,row.after);if(readFileSync(row.path,"utf8")!==row.after)throw Error("Written lock changed: "+row.path);console.log(row.path);}
 console.log("Reconciled "+planned.length+" locks");
}

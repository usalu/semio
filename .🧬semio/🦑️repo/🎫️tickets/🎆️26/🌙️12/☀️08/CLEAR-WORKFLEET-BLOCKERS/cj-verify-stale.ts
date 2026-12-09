import{listRunsV1}from"/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts";
const root=process.argv[2]!,directory=process.argv[3]!,started=Date.now(),rows=listRunsV1(root,{directory}),gc=rows.filter(row=>/ cache (cas )?gc/u.test(row.command));
const count=(state:string)=>gc.filter(row=>row.state===state).length;
console.log(JSON.stringify({seconds:(Date.now()-started)/1000,total:rows.length,running:rows.filter(row=>row.state==="running").length,abandoned:rows.filter(row=>row.state==="abandoned").length,gc:gc.length,gcRunning:count("running"),gcAbandoned:count("abandoned")}));
console.log(JSON.stringify(gc.find(row=>row.state==="abandoned")));

import {join,resolve} from "node:path";
const ticket=resolve(process.argv[2]!),base=join(ticket,"🗑️generated"),repo=join(base,"recovery-seed/repo");
let failed=false;
const groups=process.argv.slice(3);
if(groups.includes("topology-reader")&&!groups.includes("held-snapshot"))groups.push("held-snapshot");
for(const group of groups){
 const config=join(base,"routes",`ts-scope-${group}.json`),child=Bun.spawn([repo,"tools","exec","--light","tsc","--","--project",config,"--pretty","false"],{stdout:"pipe",stderr:"pipe",env:process.env});
 const [out,err,status]=await Promise.all([new Response(child.stdout).text(),new Response(child.stderr).text(),child.exited]);
 await Bun.write(join(base,"routes",`ts-${group}-final.log`),out+err);
 console.log(JSON.stringify({group,status,output:out+err}));if(status!==0)failed=true;
}
if(failed)process.exitCode=1;

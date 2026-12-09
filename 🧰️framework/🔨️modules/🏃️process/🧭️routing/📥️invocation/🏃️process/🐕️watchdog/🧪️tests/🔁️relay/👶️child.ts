import{spawn}from"node:child_process";
import{admissionWaitRelayEnvironmentV1,beginAdmissionWaitV1,createAdmissionWaitRelayV1}from"../../🟦️.ts";
const[mode,waitText,workText,grandchild]=process.argv.slice(2),wait=Number(waitText),work=Number(workText);
const delay=(milliseconds:number)=>new Promise<void>(resolve=>setTimeout(resolve,milliseconds));
const busy=async(milliseconds:number)=>{const end=performance.now()+milliseconds;while(performance.now()<end)await delay(2);};
if(mode==="wait-work"){const end=beginAdmissionWaitV1();await delay(wait);end();await busy(work);}
if(mode==="native-rows"){const rows:string[]=JSON.parse(await Bun.file(grandchild!).text());process.stderr.write(rows[0]!);await delay(wait);process.stderr.write(rows[1]!);await busy(work);}
if(mode==="die-in-wait"){beginAdmissionWaitV1();await delay(wait);process.exit(3);}
if(mode==="relay-grandchild"){
 const relay=createAdmissionWaitRelayV1(),child=spawn(process.execPath,[process.argv[1]!,"wait-work",waitText!,workText!],{env:admissionWaitRelayEnvironmentV1(process.env),stdio:["ignore","inherit","pipe"]});
 child.stderr!.on("data",bytes=>relay.feed(bytes));await new Promise<void>(resolve=>child.once("close",()=>{relay.end();resolve();}));
}

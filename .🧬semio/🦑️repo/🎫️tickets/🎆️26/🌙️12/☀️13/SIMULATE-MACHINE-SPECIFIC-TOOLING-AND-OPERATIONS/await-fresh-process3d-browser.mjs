const endpoint=process.argv[2], portLog=process.argv[3];
const started=Date.now();
while(Date.now()-started<2400000){
  let ready=false;
  try {
    const response=await fetch(endpoint,{signal:AbortSignal.timeout(1800)});
    ready=response.ok && (await response.text()).includes("<html");
  } catch {}
  if(ready){
    console.log("The upgraded Process3D preview returned HTTP 200.");
    const test=Bun.spawn(["bun",import.meta.dir+"/process3d-retained-browser-check.mjs",endpoint],{
      env:{...process.env,PROCESS3D_REQUIRE_ROUTED:"1"},stdout:"inherit",stderr:"inherit",
    });
    process.exit(await test.exited);
  }
  if(await Bun.file(portLog).exists()){
    const s=(await Bun.file(portLog).text()).trim();
    if(/(?:error: could not compile|native-build\] shutdown: breach|Bun v[\d.]+ \(macOS arm64\)$|Cancelled \(SIGINT\); leases released)/m.test(s.slice(-2500))){
      console.error("Fresh preview exited before starting the browser.");
      process.exit(1);
    }
  }
  await Bun.sleep(5000);
}
console.error("The upgraded preview did not start within the observation window.");
process.exit(1);

export function politeImageRunnerV1(device,run){
 if(!/^\/dev\/disk[0-9]+$/u.test(device)||typeof run!=="function")throw Error("Exact polite image device required");
 return async(program,args,signal)=>{if(program!=="/usr/bin/hdiutil"||!Array.isArray(args)||!(args.length===2&&(args[0]==="info"&&args[1]==="-plist"||args[0]==="detach"&&args[1]===device)))throw Error("Exact polite image command required");return run(program,args,signal);};
}

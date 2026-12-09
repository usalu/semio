export function sampledConsoleLogV1(log, now) {
 const seen = new Map();
 return (...args) => {
  const text = args[0];
  const key = typeof text !== "string" ? undefined : text.startsWith("[actor] [TRACE] guest linear memory ") ? "memory" : text.startsWith("[actor] [TRACE] reactor more-work streak") ? "reactor" : text.startsWith("[actor] [TRACE] turn phase ") ? "phase" : undefined;
  if (key !== undefined) { const at = now(), previous = seen.get(key); if (previous !== undefined && at - previous < 1000) return; seen.set(key, at); }
  return log(...args);
 };
}
export function guestConsoleModeV1(environment, example, houseFormat, viewerOnly) {
 const value=environment.BIM_SMOKE_GUEST_CONSOLE;
 if(value===undefined)return false;
 if(!["sample","slots","observe"].includes(value)||environment.BIM_SMOKE_GUEST_DIAGNOSTICS!=="1"||environment.BIM_SMOKE_GBXML_GUARD!=="1"||example!=="house"||houseFormat!=="gbxml"||viewerOnly||!/^[0-9a-f]{64}$/i.test(environment.BIM_SMOKE_COMPONENT_SHA256??""))throw new Error("Guest console control requires diagnostics-on guarded isolated House gbXML and a pinned component");
 return value;
}
function isolateSlotDebug(console, setInterval) {
 const debug=console.debug.bind(console);
 let dropped=0;
 console.debug=(...args)=>{
  if(typeof args[0]==="string"&&args[0].startsWith("[TRACE] typed-operation slots ")) { dropped++; return; }
  return debug(...args);
 };
 setInterval(()=>{if(dropped>0){console.info(`[BIM guest console] suppressed ${dropped} typed-operation slot messages`);dropped=0;}},1000);
 console.info("[BIM guest console] suppressed WASI typed-operation slots");
}
export function guestConsolePrefixV1(mode="sample") {
 if(mode==="observe")return "";
 if(mode==="slots")return `(${isolateSlotDebug.toString()})(console,setInterval);\n`;
 return `console.log = (${sampledConsoleLogV1.toString()})(console.log.bind(console), () => performance.now());\nconsole.info("[BIM guest console] sampled actor trace: memory, reactor, phase");\n`;
}

from lib import edit
R='reason?:"capacity"|"too-large"'
edit("🔬️gates/🟦️.ts",[
('ran?:LandRanV1;reason?:"capacity"|"too-large"}>;\n/** 🧪️ The outcome of a test run','ran?:LandRanV1;reason?:"capacity"|"too-large"|"baseline"}>;\n/** 🧪️ The outcome of a test run'),
('unverified?:boolean;reason?:"capacity"|"too-large";tail?:string;seconds?:number}>;','unverified?:boolean;reason?:"capacity"|"too-large"|"baseline";tail?:string;seconds?:number}>;'),
('const waiting=(fresh:readonly unknown[]):Readonly<{unverified?:true;reason?:"capacity"|"too-large"}>=>fresh.length===0&&expired.length>0?{unverified:true,reason:"capacity"}:{};',
 'const waiting=(fresh:readonly unknown[],open:readonly unknown[]):Readonly<{unverified?:true;reason?:"capacity"|"too-large"|"baseline"}>=>fresh.length>0?{}:expired.length>0?{unverified:true,reason:"capacity"}:open.length>0?{unverified:true,reason:"baseline"}:{};'),
('fresh=split?.refused??red,excused=','fresh=split?.refused??red,open=split?.unverified??[],excused='),
('return {passed:fresh.length===0&&expired.length===0&&bound.length+excused>0,lines:[...fresh.map(named),...shown,','return {passed:fresh.length===0&&open.length===0&&expired.length===0&&bound.length+excused>0,lines:[...fresh.map(named),...open.map(named),...shown,'),
('failures:fresh,notVerified,expired,...waiting(fresh),','failures:fresh,notVerified,expired,...waiting(fresh,open),'),
('  return {...outcome,passed:split.passed,lines:split.lines};','  return {...outcome,passed:split.passed,lines:split.lines,...split.outcome==="unverified"?{unverified:true,reason:"baseline" as const}:{}};'),
('const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity"|"too-large";','const timed=async(id:LandGateIdV1,skip:LandTextKeyV1|undefined,work:()=>Promise<{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity"|"too-large"|"baseline";'),
('let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity"|"too-large";','let outcome:{passed:boolean;lines:readonly string[];unverified?:boolean;reason?:"capacity"|"too-large"|"baseline";'),
])
edit("📖️texts/🟦️.ts",[
('reason?:"capacity"|"too-large"):LandTextKeyV1=>reason==="capacity"?"gate.not-run-capacity":reason==="too-large"?"gate.too-large":"gate.unverified";',
 'reason?:"capacity"|"too-large"|"baseline"):LandTextKeyV1=>reason==="capacity"?"gate.not-run-capacity":reason==="too-large"?"gate.too-large":reason==="baseline"?"gate.not-verified-baseline":"gate.unverified";'),
])

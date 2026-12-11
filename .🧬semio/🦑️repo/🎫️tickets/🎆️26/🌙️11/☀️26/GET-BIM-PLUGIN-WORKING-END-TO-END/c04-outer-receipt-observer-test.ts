import {readFile} from "node:fs/promises";
import {isDeepStrictEqual} from "node:util";

const patch=await readFile(new URL("./c04-outer-receipt-observer.patch",import.meta.url),"utf8"),lines=patch.split("\n").filter(line=>line.startsWith("+")&&!line.startsWith("+++ ")).map(line=>line.slice(1)).join("\n"),logs:unknown[][]=[];
const run=new Function("receipt","accounted","console",lines),consoleStub={error:(...values:unknown[])=>logs.push(values)},receipt={input:{operation:1n,generation:2n,epoch:3n},spent:{copiedItems:4n,copiedBytes:5n,retainedCapacityBytes:6n,releasedBytes:7n},workUnitsSpent:8n,failure:{tag:"semantic"}};
run(receipt,true,consoleStub);if(logs.length!==1||logs[0]?.[0]!=="[actor-outer-receipt]")throw Error("Receipt observer did not report");
const expected={operation:"1",generation:"2",epoch:"3",copiedItems:"4",copiedBytes:"5",retainedCapacityBytes:"6",releasedBytes:"7",workUnitsSpent:"8"};if(!isDeepStrictEqual(JSON.parse(String(logs[0]?.[1])),expected))throw Error("Receipt observer fields differ");
run({...receipt,failure:{tag:"authority"}},true,consoleStub);run(receipt,false,consoleStub);if(logs.length!==1)throw Error("Observer reported a nonsemantic or unaccounted refusal");
console.log("staged outer-receipt observer: synthetic checks passed");

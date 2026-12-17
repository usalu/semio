import {createInterface} from "node:readline";
const mode=process.argv[2],nonce="a".repeat(64),lines=createInterface({input:process.stdin,crlfDelay:Infinity})[Symbol.asyncIterator]();
console.log(JSON.stringify({version:1,kind:"hello",pid:process.pid,nonce}));
const request=JSON.parse((await lines.next()).value);if(request.parent!==process.ppid||request.nonce!==nonce||request.secret!=="c".repeat(32)||request.hubOrigin!=="http://127.0.0.1:12345")throw Error("Wrong private request");
console.log(JSON.stringify({version:1,kind:"ready",nonce,sourceDigest:mode==="wrong"?"d".repeat(64):request.digest,pid:process.pid,owner:"s:test",port:1234}));
if(mode==="exit")process.exit(3);
const finish=JSON.parse((await lines.next()).value);if(finish.kind!=="finish"||finish.nonce!==nonce)throw Error("Wrong finish");
await lines.return?.();

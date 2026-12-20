import "./🟦️.ts";
import {expect,test} from "bun:test";
import {systemHelperReapPortsV1} from "../🟦️.ts";
test("a changed process age prevents escalation",async()=>{
 const ages=["10:00","10:00","00:01"],signals:string[]=[];
 const ports=systemHelperReapPortsV1("darwin",{run:async()=>ages.shift()??"00:01",kill:(_pid,signal)=>{signals.push(signal);},sleep:async()=>{}});
 expect(await ports.terminate(12,600000,0)).toBe(false);expect(signals).toEqual(["SIGTERM"]);
});

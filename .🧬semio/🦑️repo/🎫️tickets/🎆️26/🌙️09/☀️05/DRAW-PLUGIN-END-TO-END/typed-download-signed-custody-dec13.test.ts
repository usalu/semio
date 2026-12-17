import {expect,test} from "bun:test";
import {SignedDownloadCustody} from "./typed-download-signed-custody-dec13";
const token={receiver:0,operation:18446744073709551615n,generation:7n,sequence:2,attempt:1};
const payload=new TextEncoder().encode(JSON.stringify(["x.svg","image/svg+xml","identity",3]));
test("captures before ACK and never redirects a stale token to a successor",()=>{
 const custody=new SignedDownloadCustody<object,object>(1), child={}, life={}, other={};
 const row=custody.capture(token,payload,child,life);
 expect(custody.capture({...token},payload,child,life)).toBe(row);
 expect(()=>custody.capture(token,payload,other,life)).toThrow("conflict");
 expect(()=>custody.capture({...token,attempt:2},payload,child,life)).toThrow("full");
 expect(custody.find({...token,attempt:2})).toBeUndefined();
 expect(custody.transferred({...row,child:other})).toBe(false);
 expect(custody.find(token)).toBe(row);
 expect(custody.transferred(row)).toBe(true);
 expect(custody.size).toBe(0);
});

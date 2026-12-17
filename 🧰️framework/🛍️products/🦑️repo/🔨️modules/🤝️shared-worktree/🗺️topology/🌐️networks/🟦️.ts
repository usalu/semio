import {networkInterfaces} from "node:os";
import type {FleetServerV1} from "../📖️reader/🟦️.ts";

/** 🌐️ The networks of the workers of a group server as CIDR text: the pinned `network` when an operator set one, otherwise one network per private IPv4 interface of this machine at the moment of rendering (so the exports and rules follow the machine to another subnet when a plan is rendered again). */
export function serverNetworksV1(server:FleetServerV1,interfaces?:ReturnType<typeof networkInterfaces>):readonly string[]{
 if(server.network!==undefined)return [server.network];
 const found=new Set<string>();
 for(const rows of Object.values(interfaces??networkInterfaces()))for(const row of rows??[]){
  const parts=row.address.split(".").map(Number),bits=Number(row.cidr?.split("/")[1]);
  if(row.family!=="IPv4"||row.internal||parts.length!==4||!Number.isInteger(bits)||bits<8||bits>30||(parts[0]===169&&parts[1]===254))continue;
  const value=((parts[0]!<<24)|(parts[1]!<<16)|(parts[2]!<<8)|parts[3]!)>>>0,mask=(0xFFFFFFFF<<(32-bits))>>>0,base=(value&mask)>>>0;
  found.add(`${base>>>24}.${(base>>>16)&255}.${(base>>>8)&255}.${base&255}/${bits}`);
 }
 return [...found].sort();
}

/** 💽️ The free disk of every Mac over a time window, from the measurement rings each Mac publishes (`origins/<mac>/metrics`), one JSON line per Mac: values by the hour. Reads only. Usage: disk-course.ts <from HH:MM, today> [id] */
import {readSeriesV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📈️metrics/🟦️.ts";
import {existsSync,readdirSync} from "node:fs";
const O="/Users/Shared/semio-store/v1/origins/",[h,m]=(process.argv[2]??"06:30").split(":").map(Number),from=new Date();from.setHours(h!,m!,0,0);
const id=process.argv[3]??"host.disk.free";
for(const origin of readdirSync(O).filter(name=>/^g1-m\d\d$/u.test(name)).sort()){
 if(!existsSync(O+origin+"/metrics"))continue;
 try{
  const series:any=readSeriesV1({directory:O+origin+"/metrics",fromMs:from.getTime(),toMs:Date.now(),ids:[id]});
  console.log(JSON.stringify({origin,keys:Object.keys(series),series:JSON.stringify(series).slice(0,Number(process.env.CUT??400))}));
 }catch(error){console.log(JSON.stringify({origin,error:String(error).slice(0,160)}));}
}

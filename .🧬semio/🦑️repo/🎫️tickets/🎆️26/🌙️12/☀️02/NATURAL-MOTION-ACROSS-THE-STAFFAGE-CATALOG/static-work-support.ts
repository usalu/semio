/** 🚶 Sample native foot and object contacts against independent three.js world coordinates. */
import {readFileSync} from "node:fs";
import {dir,native} from "./animal-rig";
export const humans=dir.replace("🐕️animals","👤️humans");
export const jobs={"walking-toddler":["squat-and-stand"],"worker-with-jackhammer":["break-and-rock"],"person-in-winter-coat":["stamp-feet"],"worker-carrying-box":["set-down"],"person-with-umbrella":["rain-gust-sway","close-umbrella"],"tour-guide":["turn-and-wave"],"waiter-with-tray":["serve-at-table"],"standing-adult":["shiver"],"seated-office-worker":["settle-back"],"leaning-person":["push-off"]};
export function screen(a,c){
 return c.contacts.map(s=>{const anchor=a.anchors.find(x=>x.id===s.anchor),start=native(a,c,s.fromS).point(anchor);let d=0,h=0,y=0;
 for(let j=0;j<=96;j++){const t=Math.min(s.toS-1e-8,s.fromS+(s.toS-s.fromS)*j/96),p=native(a,c,t).point(anchor);d=Math.max(d,Math.hypot(p.x-start.x,p.z-start.z));h=Math.max(h,Math.abs(p.y));y=Math.max(y,Math.abs(p.y-start.y));}
 return [s.anchor,Math.round(d*1000),Math.round(h*1000),Math.round(y*1000)];});
}
if(import.meta.main)for(const [slug,clips] of Object.entries(jobs)){
 const a=JSON.parse(readFileSync(humans+"/"+slug+"/🔣️.json","utf8")).asset;
 for(const id of clips){const c=a.clips.find(k=>k.id===id);console.log(slug,id,screen(a,c),screen(a,{...c,rootMotion:"plant"}));}
}
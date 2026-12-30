/** 🧭️ Screen the original hillside siting candidates against EU-DEM surface elevations. */
const {pointAt}=require("./measure-relief.cjs");
const fs=require("node:fs");
const {setTimeout: delay}=require("node:timers/promises");
const sites=JSON.parse(fs.readFileSync("🎓️teaching/🏛️architecture/🧍️staffage/🔨️modules/🗂️catalog/🏠️house/🌍️context/🔣️.json","utf8"));
const expected={"hillside-badminton-house":0.4,"slope-cantilever-house":0.25,"stacked-box-house":0.15};
const original={"hillside-badminton-house":[46.491,6.724],"slope-cantilever-house":[41.195,-7.561],"stacked-box-house":[48.366,15.417]};
(async()=>{
 for(const [id,target] of Object.entries(expected)){
  const [originalLatitude, originalLongitude] = original[id];
  const s = { ...sites[id], latitude: originalLatitude, longitude: originalLongitude };
  const focused = process.argv.includes("--refine");
  const centers = {
    "hillside-badminton-house": [46.496, 6.725],
    "slope-cantilever-house": [41.192, -7.562],
    "stacked-box-house": [48.363, 15.415]
  };
  const [latitude, longitude] = focused ? centers[id] : [s.latitude, s.longitude];
  const spacing = focused ? [0.0007, 0.0009] : [0.0015, 0.002];
  const seeds = [-2,-1,0,1,2].flatMap(a => [-1,0,1,2].map(b => [
    +(latitude + a * spacing[0]).toFixed(4),
    +(longitude + b * spacing[1]).toFixed(4)
  ]));
  const locations=seeds.flatMap(([lat,lon])=>[[lat,lon],pointAt(lat,lon,(s.viewAzimuth+180)%360,60),pointAt(lat,lon,s.viewAzimuth,60),pointAt(lat,lon,s.viewAzimuth,650)]);
  const url=new URL("https://api.opentopodata.org/v1/eudem25m");
  url.searchParams.set("locations",locations.map(p=>p.map(x=>x.toFixed(7)).join(",")).join("|"));
  const body=await (await fetch(url,{signal:AbortSignal.timeout(15000)})).json();
  if(body.status!=="OK") throw Error(JSON.stringify(body));
  const data=seeds.map(([lat,lon],i)=>{
    const [center,up,down,far]=body.results.slice(i*4,i*4+4).map(r=>r.elevation);
    const slope=(up-down)/120;
    const cost=Math.abs(slope-target)+(center<down||center>up?1:0)+(center<far?0.35:0)+0.01*Math.hypot((lat-s.latitude)*700,(lon-s.longitude)*550);
    return {lat,lon,center:Math.round(center),slopePct:Math.round(slope*100),downM:Math.round(down),at650M:Math.round(far),cost};
  });
  const ranked=data.toSorted((a,b)=>a.cost-b.cost);
  console.log(id,JSON.stringify({current:data.find(x=>x.lat===s.latitude&&x.lon===s.longitude),shortlist:ranked.slice(0,5)}));
  await delay(1100);
 }
})().catch(error=>{console.error(error.message);process.exitCode=1;});

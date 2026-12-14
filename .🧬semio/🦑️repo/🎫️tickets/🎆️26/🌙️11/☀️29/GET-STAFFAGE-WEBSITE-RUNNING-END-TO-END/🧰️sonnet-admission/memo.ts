import {nxAuthorizerMemoBaseV1,nxAuthorizerMemoFileV1,readNxAuthorizerMemoV1} from "/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛠️tools/🔏️authorizers/🧊️memo/🟦️.ts";
const W="/Users/ueli/Documents/semio";
for(const e of Bun.file(process.argv[2]!).text().then?[]:[]){}
const entries=(await Bun.file(process.argv[2]!).text()).trim().split("\n");
for(const e of entries){const f=nxAuthorizerMemoFileV1(nxAuthorizerMemoBaseV1(process.env),W,e,true);const m=await readNxAuthorizerMemoV1(f);
 if(!m){console.log("NOMEMO",e.slice(-40),f);continue}
 const abs=Object.entries(m.marks).filter(([k,v])=>String(v).endsWith("@absent"));
 const obs=m.observations.filter((o:any)=>o.kind==="package"&&o.candidate===null);
 console.log("MEMO",e.slice(-40),f.slice(-30),"files",m.manifest.sources.length,"absent marks",JSON.stringify(abs),"null obs",JSON.stringify(obs.map((o:any)=>[o.specifier,o.from])));}

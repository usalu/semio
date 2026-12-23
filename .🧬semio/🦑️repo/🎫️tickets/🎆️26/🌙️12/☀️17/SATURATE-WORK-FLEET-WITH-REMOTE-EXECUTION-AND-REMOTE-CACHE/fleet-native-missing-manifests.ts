import {readFileSync,existsSync,statSync} from "node:fs";
for (const w of ["✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing","✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster","."]) {
  const ws=(Bun.TOML.parse(readFileSync(w+"/Cargo.toml","utf8")) as any).workspace??{};
  const miss=Object.entries(ws.dependencies??{}).filter(([,v]:any)=>v?.path&&!existsSync(`${w}/${v.path}/Cargo.toml`)).map(([k])=>k);
  const mm=(ws.members??[]).filter((m:string)=>!m.includes("*")&&!existsSync(`${w}/${m}/Cargo.toml`));
  console.log(w,"| members",ws.members?.length,"| missing deps",miss.length,miss.slice(0,20),"| missing members",mm.length,mm.slice(0,12),"|",statSync(w+"/Cargo.toml").mtime.toISOString());
}

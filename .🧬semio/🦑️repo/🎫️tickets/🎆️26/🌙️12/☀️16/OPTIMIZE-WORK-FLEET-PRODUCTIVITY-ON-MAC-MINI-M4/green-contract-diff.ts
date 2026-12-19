/** 🔬️ Compares the contract digests of the newest green receipts with the live tree's. */
import {readdirSync,readFileSync} from "node:fs";
import {greenContractsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/📜️contracts/🟦️.ts";
const dir="/Users/Shared/semio-store/v1/fleet/green/darwin-arm64";
const live=greenContractsV1(process.cwd())??{};
for(const name of readdirSync(dir).filter(n=>!n.startsWith("._")&&n.endsWith(".json")).sort().reverse().slice(0,3)){
  const r=JSON.parse(readFileSync(`${dir}/${name}`,"utf8"));
  const keys=new Set([...Object.keys(live),...Object.keys(r.contracts??{})]);
  console.log(name,[...keys].filter(k=>live[k]!==r.contracts?.[k]).map(k=>`${k.split("/").slice(-3).join("/")} live=${live[k]?.slice(0,8)} receipt=${r.contracts?.[k]?.slice(0,8)}`));
}

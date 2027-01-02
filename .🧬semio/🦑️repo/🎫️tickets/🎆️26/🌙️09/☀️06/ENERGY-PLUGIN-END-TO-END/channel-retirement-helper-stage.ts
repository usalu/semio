import {readFileSync} from "node:fs";import {createHash} from "node:crypto";
const base="🧰️framework/🛍️products/💻️os/🔨️modules/📡️spr/🧵️channel/🧩️command-decode/";
const pins=new Map([
 ["🦀️.rs","a8682d3e9ac7ce6809190d4937bb2a9431b7ba71855b8638a38d6e809e6fcd63"],
 ["🛣️route-and-media-decode/🦀️.rs","1d2ecf33a0833c77ccb659fc5f3c828594951c42d83be7cb20be8a34a7505a37"],
 ["📦️archive-decode/🦀️.rs","9e24c11aaa62ee635d3f707ef0fdd837c31a732f843309f8f6e297c81534aead"]
]);
function one(s:string,a:string,b:string){if(s.split(a).length!==2)throw Error("retirement anchor drift");return s.replace(a,b)}
export function buildRetirement(){
 const out=new Map<string,{before:string,after:string}>();for(const [p,h]of pins){const path=base+p,before=readFileSync(path,"utf8");if(createHash("sha256").update(before).digest("hex")!==h)throw Error("preimage drift "+path);out.set(path,{before,after:before})}
 const root=out.get(base+"🦀️.rs")!;
 const helper=`fn close_rejected(rejected: &mut Option<Vec<u8>>, maximum_bytes: usize) -> Option<(bool, usize)> {
    let bytes = rejected.as_ref()?;
    if bytes.len() > maximum_bytes { return Some((false, 0)); }
    let bytes = rejected.take().expect("rejected field remains retained");
    let released = bytes.len();
    drop(bytes);
    Some((false, released))
}

`;
 root.after=one(root.after,'#[path = "📦️archive-decode/🦀️.rs"]',helper+'#[path = "📦️archive-decode/🦀️.rs"]');
 for(const [suffix,why] of [["🛣️route-and-media-decode/🦀️.rs","rejected media export field"],["📦️archive-decode/🦀️.rs","rejected archive field remains retained"]]){
  const f=out.get(base+suffix)!;const old=`        if let Some(bytes) = self.rejected.as_ref() {
            if bytes.len() > maximum_bytes {
                return (false, 0);
            }
            let bytes = self.rejected.take().expect("${why}");
            let released = bytes.len();
            drop(bytes);
            return (false, released);
        }`;
  f.after=one(f.after,old,"        if let Some(result) = close_rejected(&mut self.rejected, maximum_bytes) { return result; }");
 }
 return out
}
if(import.meta.main)console.log(JSON.stringify({files:buildRetirement().size}));

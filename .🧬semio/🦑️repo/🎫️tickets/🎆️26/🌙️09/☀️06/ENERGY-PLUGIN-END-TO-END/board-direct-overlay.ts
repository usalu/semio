import { plugin } from "bun";
import { resolve, dirname } from "node:path";
const root = resolve("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/🟦️.tsx");
const path = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🖥️Board2dHost/annotations.tsx";
const proc = Bun.spawn(["repo","fleet","mesh","call","g1-m07","read","--json","--input="+JSON.stringify({paths:[path]})], {stdout:"pipe",stderr:"pipe"});
const output = await new Response(proc.stdout).text(); if(await proc.exited) throw Error(await new Response(proc.stderr).text());
const row=JSON.parse(output).result.rows[0]; const raw=Buffer.from(row.base64,"base64"); const hash="2a83c4428b97768675aab13405fe3dee3eb1501688739de88d13829d5660770b"; if(raw.length!==1479||row.sha256!==hash||new Bun.CryptoHasher("sha256").update(raw).digest("hex")!==hash)throw Error("Peer changed");
const board=await Bun.file(root).text(); if(new Bun.CryptoHasher("sha256").update(board).digest("hex")!=="2dea4851227c71af248c14a34124de96f9990ab217397ce2ed95dd925c33ed36")throw Error("Board root changed");
const annotation=resolve(path); plugin({name:"board-only",setup(b){b.onResolve({filter:/annotations\.tsx/},args=>{const p=resolve(args.resolveDir??dirname(args.importer),args.path);return p===annotation?{path:p,namespace:"file"}:undefined});b.onLoad({filter:/Board2dHost\/(annotations|🟦️)\.tsx/,namespace:"file"},args=>args.path===root?{contents:board.replaceAll("./annotations","./annotations.tsx"),loader:"tsx"}:args.path===annotation?{contents:raw.toString("utf8"),loader:"tsx"}:undefined)}});
console.log("BOARD_IMPORT_BEGIN"); try {await import(root);console.log("BOARD_IMPORT_OK")}catch(error){console.error("BOARD_IMPORT_FAILURE",error);process.exitCode=1}

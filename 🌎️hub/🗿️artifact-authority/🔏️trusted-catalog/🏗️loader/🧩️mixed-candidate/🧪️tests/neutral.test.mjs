import {test,expect} from "bun:test";
import {createHash} from "node:crypto";
import {Database} from "bun:sqlite";

const root=`${process.cwd()}/🌎️hub/🗿️artifact-authority/🔏️trusted-catalog`,schema=`${root}/🧬️schema`;
const witness=await Bun.file(`${schema}/🧩️release-witness/🧪️tests/🔣️.json`).json();
const mixed=await Bun.file(`${schema}/🧩️mixed-bundle/🧪️tests/🔣️.json`).json();
const physical=await Bun.file(`${root}/🧾️descriptor/💾️retained-assets/🧩️grouped-module/🧪️tests/🔣️.json`).json();
const {trustedMixedProfileGenerationV1,verifyTrustedMixedProfileGenerationV1}=await import(`${schema}/🧩️mixed-bundle/🔏️generation/🟦️.ts`);

test("private mixed chain binds actual witness, module and unique factory routes",()=>{
 const bundle=structuredClone(mixed.bundle),group=bundle.packages[0],w=witness.witness;group.group=w.transport;group.groupOwnerSha256=w.groupOwnerSha256;group.groupEvidenceSha256=w.groupEvidenceSha256;group.pluginModule=w.moduleRecord;group.releaseWitness=witness.releaseWitness;
 const generation=trustedMixedProfileGenerationV1(bundle,"fixture");bundle.profiles[0].generationId=generation;verifyTrustedMixedProfileGenerationV1(bundle,"fixture");
 const index=structuredClone(witness.index);index.generationId=generation;const sha=b=>createHash("sha256").update(b).digest("hex"),module=Buffer.from(`${JSON.stringify(physical.manifest)}\n`),bytes=Buffer.from(witness.utf8);
 expect(bytes.length).toBe(group.releaseWitness.byteLength);expect(sha(bytes)).toBe(group.releaseWitness.sha256);expect(module.length).toBe(group.pluginModule.byteLength);expect(sha(module)).toBe(group.pluginModule.sha256);expect(index.sourceCutDigest).toBe(group.group.sourceCutDigest);expect(index.groups[0].releaseWitness).toEqual(group.releaseWitness);expect(index.generationId).toBe(generation);
 const db=new Database(":memory:");try{for(const [app,expected] of [["example#editor","editors"],["example#viewer","viewers"]]){const rows=db.query("SELECT json_extract(f.value, ?3) component FROM json_each(?1, ?4) f JOIN json_each(f.value, ?5) a WHERE a.value=?2").all(JSON.stringify(group.group),app,"$.component","$.factories","$.apps");expect(rows).toEqual([{component:expected}]);}expect(db.query("SELECT count(*) n FROM json_each(?1, ?2) f JOIN json_each(f.value, ?3) a WHERE a.value=?4").get(JSON.stringify(group.group),"$.factories","$.apps","unowned").n).toBe(0);}finally{db.close();}
 bundle.packages[0].releaseWitness.sha256="0".repeat(64);expect(()=>verifyTrustedMixedProfileGenerationV1(bundle,"fixture")).toThrow();
});

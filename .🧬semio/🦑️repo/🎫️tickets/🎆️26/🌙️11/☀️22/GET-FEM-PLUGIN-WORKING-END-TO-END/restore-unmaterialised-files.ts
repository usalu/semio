/** 🪺️ Restores files the replica state records as present (`put` with a sha256) but that are missing from the worktree, byte-exactly from the store's content-addressed blobs: the content the fleet already holds, so the replica publishes nothing afterwards. Skips a path that exists, a blob that is missing, or a blob whose hash differs from its name; writes a temporary file next to the target and renames it. Without --apply it prints the plan only.
 * Usage: bun restore-unmaterialised-files.ts <worktree> <store root> [--apply] [--prefix <relative path prefix>]
 * @see ../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/README.md
 * @see ../../../🌙️12/☀️07/HARDEN-WINDOWS-WORKERS-AGAINST-REDIRECTOR-BUGCHECKS/restore-torn-files.py */
import {createHash} from "node:crypto";
import {existsSync,mkdirSync,readFileSync,renameSync,writeFileSync} from "node:fs";
import {dirname,join} from "node:path";
import {loadLocal,tablesV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🟦️.ts";
import {localPathsV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/📇️book/🟦️.ts";

const [worktree,store]=process.argv.slice(2) as [string,string],apply=process.argv.includes("--apply"),prefixAt=process.argv.indexOf("--prefix"),prefix=prefixAt<0?"":process.argv[prefixAt+1]!,tables=tablesV1();
await loadLocal(localPathsV1(worktree),tables,"read");
const book=tables.book as unknown as {count:number;name(id:number):string},counts={missing:0,restored:0,noBlob:0,badBlob:0};
for(let id=0;id<book.count;id++){
 const path=book.name(id);
 if(!path.startsWith(prefix)||path.startsWith(".git/")||tables.files.operationAt(id)!=="put")continue;
 const sha=tables.files.shaAt(id),target=join(worktree,...path.split("/"));
 if(sha===undefined||existsSync(target))continue;
 counts.missing++;
 if(!apply){if(counts.missing<=20)console.log(`plan ${path}`);continue;}
 const blob=join(store,"v1","blobs",sha.slice(0,2),sha);
 if(!existsSync(blob)){counts.noBlob++;console.log(`skip ${path}: blob ${sha} absent`);continue;}
 const body=readFileSync(blob);
 if(createHash("sha256").update(body).digest("hex")!==sha){counts.badBlob++;console.log(`skip ${path}: blob ${sha} does not hash to its name`);continue;}
 mkdirSync(dirname(target),{recursive:true});
 const temporary=`${target}.restore-${process.pid}.tmp`;writeFileSync(temporary,body);renameSync(temporary,target);counts.restored++;
}
console.log(JSON.stringify(counts));

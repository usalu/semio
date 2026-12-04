import assert from "node:assert/strict";
import { closeSync, fstatSync, lstatSync, mkdtempSync, openSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";
const home = mkdtempSync(join(process.argv[3],"handle-"));
try {
    for (const [index,row] of JSON.parse(readFileSync(process.argv[2],"utf8")).entries()) {
        const path = join(home, String(index)), fd = openSync(path,"wx");
        try {
            if (!row.original) {
                renameSync(path,path+".moved");
                writeFileSync(path,"other");
            }
            const held = fstatSync(fd,{bigint:true}), named = lstatSync(path,{bigint:true});
            assert.equal(held.dev === named.dev && held.ino === named.ino && held.nlink === 1n,row.accepted);
            console.log(index,row.accepted);
        } finally { closeSync(fd); }
    }
} finally { rmSync(home,{recursive:true}); }

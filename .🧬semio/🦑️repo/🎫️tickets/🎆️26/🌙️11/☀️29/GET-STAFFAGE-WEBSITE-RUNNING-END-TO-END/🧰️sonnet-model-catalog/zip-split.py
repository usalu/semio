"""Moves writeZipFile (the only Node-dependent part) out of the browser-shared ZIP module into 🗜️zip/💾️file/🟦️.ts; run once."""
import os
R="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage"
p=R+"/🔨️modules/📤️export/🗜️zip/🟦️.ts"
s=open(p).read()
a=s.index("/** 🌊️ Streams the same archive")
b=s.index("const latin1")
streamed=s[a:b]
s=s[:a]+s[b:]
s=s.replace('import { createHash } from "node:crypto";\nimport { open } from "node:fs/promises";\n\n','')
s=s.replace("const record = (entry","/** 🧱️ The local header and the central directory entry of one member at `offset`. */\nexport const zipRecord = (entry")
s=s.replace("const ending = (count","/** 🏁️ The end-of-directory record. */\nexport const zipEnding = (count")
s=s.replace("= record(entry, offset)","= zipRecord(entry, offset)").replace("ending(entries.length","zipEnding(entries.length")
s=s.replace("(stored entries, deterministic timestamps, in memory or streamed to a file)","(stored entries, deterministic timestamps)")
s=s.replace("both need the CRC-32 below.","both need the CRC-32 below. No Node import: the browser downloads load this file; `./💾️file/🟦️.ts` streams the same bytes to a file.")
open(p,"w").write(s)
streamed=streamed.replace("record(entry, offset)","zipRecord(entry, offset)").replace("ending(count","zipEnding(count").replace("{@link writeZip}","{@link writeZip}")
d=R+"/🔨️modules/📤️export/🗜️zip/💾️file"
os.makedirs(d,exist_ok=True)
open(d+"/🟦️.ts","w").write('''/** 💾️ Streams a ZIP archive to a file (Node only): the bytes of `writeZip` of `../🟦️.ts`, one member in memory at a time.
 *
 * @see ../🟦️.ts — the in-memory writer, shared with the browser
 */
import { createHash } from "node:crypto";
import { open } from "node:fs/promises";
import { type ZipEntry, zipEnding, zipRecord } from "../🟦️.ts";

'''+streamed.rstrip()+"\n")
p=R+"/🔨️modules/📤️export/📦️batch/🟦️.ts"
s=open(p).read()
s=s.replace('import { writeZipFile, type ZipEntry } from "../🗜️zip/🟦️.ts";','import { type ZipEntry } from "../🗜️zip/🟦️.ts";\nimport { writeZipFile } from "../🗜️zip/💾️file/🟦️.ts";')
open(p,"w").write(s)
p=R+"/🧪️tests/🧊️model-catalog/🟦️.ts"
s=open(p).read()
s=s.replace('import { writeZip, writeZipFile } from "../../🔨️modules/📤️export/🗜️zip/🟦️.ts";','import { writeZip } from "../../🔨️modules/📤️export/🗜️zip/🟦️.ts";\nimport { writeZipFile } from "../../🔨️modules/📤️export/🗜️zip/💾️file/🟦️.ts";')
open(p,"w").write(s)

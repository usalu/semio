/** ✂️ The dropped-lines count equals the shared rows. */
import {expect,test} from "bun:test";
import rows from "../🧫️fixtures/✂️dropped-lines.json" with {type:"json"};
import {droppedLinesV1} from "../../🟦️.ts";

test.each(rows)("$name",row=>{expect(droppedLinesV1(row.base,row.head,row.incoming)).toBe(row.dropped);});

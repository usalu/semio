/** 🧾️ The start-up budget cases read by a second implementation: a third-party schema validator, and no command of the native start-up test left without a budget. */
import {expect,test} from "bun:test";
import Ajv from "ajv/dist/2020.js";
import startup from "../🚦️native-startup/🔣️.json" with {type:"json"};
import schema from "./🧬️schema/🔣️.json" with {type:"json"};
import cases from "./🔣️.json" with {type:"json"};

test("the start-up budget cases follow their schema",()=>{
 const validate=new Ajv({strict:true}).compile(schema);
 expect(validate(cases)).toBe(true);
 expect(new Set(cases.rows.map(row=>row.id)).size).toBe(cases.rows.length);
});

test("every natively served command has a start-up budget",()=>{
 const budgeted=cases.rows.map(row=>row.arguments.join(" "));
 expect(startup.rows.map(row=>row.arguments.join(" ")).filter(command=>!budgeted.includes(command))).toEqual([]);
});

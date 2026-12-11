/** 🪙️ Contract: a running Cargo grows its job tokens toward what it asked for while the cores our observed CPU use leaves free allow it, shrinks when they run out and never goes under the jobs its grant booked; the hand-computed vectors equal the Rust function.
 * @see ./🔣️.json
 * @see ./🦀️.rs
 * @see ../../📏️decision/🪙️job-tokens/🟦️.ts */
import {expect,test} from "bun:test";
import {hostJobTokensV1} from "../../📏️decision/🪙️job-tokens/🟦️.ts";
import fixture from "./🔣️.json";

test.each(fixture.cases)("$name",({name:_,expected,...facts})=>{expect(hostJobTokensV1(facts)).toBe(expected);});

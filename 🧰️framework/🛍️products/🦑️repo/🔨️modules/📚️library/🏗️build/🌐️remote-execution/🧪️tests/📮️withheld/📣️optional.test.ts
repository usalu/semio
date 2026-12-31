/** 📣️ Law by behaviour alone, so the same bytes are red on a text without the rule: a report with causes names the field an older scheduler does not know.
 * @see ../../🌡️load/📣️refusal/🟦️.ts */
import {expect,test} from "bun:test";
import {remoteExecutionOptionalFieldsV1} from "../../🌡️load/📣️refusal/🟦️.ts";

test("the causes of a report are named among the optional fields",()=>{expect(remoteExecutionOptionalFieldsV1({need:{withheld:["load"]}} as never)).toEqual(["need.withheld"]);});

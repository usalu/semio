import schema from "../🧬️schema/🔣️.json" with {type:"json"};

/** 🔎️ What one output line of Cargo says about the failure: `true` a wrapper that ended `EX_TEMPFAIL` after waiting for admission (it carries `bounds.tempfailTag`), `false` any other failed unit, `undefined` nothing. The one rule behind the failure reason of a native build, the reruns of `repo cargo` and the unit retry; the twin of `failure_line` of the native session.
 * @see ../🧪️tests/⌛️deadlines/tempfail.json */
export function failureLineV1(text:string):boolean|undefined{
 if(text.includes(schema.definitions.Policy.const.bounds.tempfailTag.trimEnd()))return true;
 return(text.includes("process didn't exit successfully")&&!text.includes("(exit status: 75)"))||text.startsWith("error[")||(text.startsWith("error: could not compile")&&text.includes("previous error"))?false:undefined;
}

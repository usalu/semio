/** 🧭 Advances over an already validated non-selected STEP statement. */
import type {IfcStepReader} from "../../../../../../../✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/step-reader.ts";

/** 🔎 Retains lexical framing and cooperative turns without allocating irrelevant argument trees. */
export async function skipValidatedStepStatement(reader:IfcStepReader):Promise<void> {
  let checkpoint=reader.at;
  while(reader.at<reader.text.length){
    const char=reader.text[reader.at];
    if(char===";"){reader.at++;return;}
    if(char==="'")await reader.string();
    else if(char==='"')await reader.value(0);
    else if(reader.text.startsWith("/*",reader.at))await reader.skip();
    else reader.at++;
    if(reader.at-checkpoint>=4096){
      checkpoint=reader.at;
      await reader.checkpoint("rail-large-scan-tail");
    }
  }
  reader.fail("step.syntax","Expected statement terminator");
}

import {test, expect} from "bun:test";
import {mergeAnswers,readAnswerFile} from "../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🔗️sharing/🟦️.ts";
import {applyResponseEvent} from "../../../../../../../✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📨️response/🟦️.ts";

test("a signed positive held answer and unsigned JSON retry are equivalent",async()=>{
 const answer={questionId:"q",label:"Count",kind:"number",value:{kind:"signed" as const,value:42n}};
 const response={id:"r",submittedAt:1,definitionVersion:"v1",answers:[answer]};
 const file=JSON.stringify({schema:"forms.answers",responses:[{...response,answers:[{...answer,value:42}]}]});
 const incoming=await readAnswerFile(file);
 expect(incoming).not.toBeNull();
 expect(incoming![0]!.answers[0]!.value).toEqual({kind:"unsigned",value:42n});
 expect(applyResponseEvent([response],{mutation:"commitResponse",response:incoming![0]!})).toEqual([response]);
 expect(mergeAnswers([response],incoming!)).toEqual({added:[],present:["r"],conflicting:[]});
});

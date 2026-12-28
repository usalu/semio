/** 🥇️ Which failure stays when an adopted stage of another name ends beside a recorded failure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️vectors.json
 * @see ./🐍️.py */
type FailureV1=Readonly<{stage:string;code:string}>;

/** 🥇️ `previous` or `next`: a failure of the same stage or one that no longer applies gives way; without a next failure the applying one stays; else a degrading code wins, and between equals the stage that comes first in `order`. */
export function readyKeptFailureV1<Failure extends FailureV1>(input:Readonly<{previous:Failure|null;next:Failure|null;applies:boolean;order:readonly string[];degradingCodes:readonly string[]}>):Failure|null{
 const {previous,next}=input;
 if(previous===null||!input.applies||previous.stage===next?.stage)return next;
 if(next===null)return previous;
 const weight=(failure:Failure):number=>input.degradingCodes.includes(failure.code)?1:0,difference=weight(previous)-weight(next);
 return (difference!==0?difference>0:input.order.indexOf(previous.stage)<input.order.indexOf(next.stage))?previous:next;
}

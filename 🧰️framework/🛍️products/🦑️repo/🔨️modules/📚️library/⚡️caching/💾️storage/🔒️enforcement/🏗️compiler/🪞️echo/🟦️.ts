/** 🪞️ Whether a failure of closing the image only repeats the failure of the body: the same error, an error caused by it, an aggregate that holds only repeats of it, or an error of the same message; the body failure alone is then the cause and the close adds nothing.
 * @see https://developer.mozilla.org/docs/Web/JavaScript/Reference/Global_Objects/AggregateError */
export function compilerCloseEchoesFailureV1(failure:unknown,closing:unknown):boolean{
 if(Object.is(failure,closing))return true;
 if(closing instanceof AggregateError)return closing.errors.length>0&&closing.errors.every(item=>compilerCloseEchoesFailureV1(failure,item));
 if(!(closing instanceof Error))return false;
 return Object.is(closing.cause,failure)||(failure instanceof Error&&failure.message===closing.message);
}

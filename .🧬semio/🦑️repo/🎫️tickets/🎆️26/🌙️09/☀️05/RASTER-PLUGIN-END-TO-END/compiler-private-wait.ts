type Scope = Readonly<{attempt:string;store:string;profile:string;owner:string;generation:string;connection:string}>;
type LiveScope={readonly issued:Scope;live:boolean;holding:boolean};
const scopes=new WeakMap<object,LiveScope>();

/** 🧪 Models an issued connection-scoped private claim; this is not a filesystem lease. */
export function createPrivateWaitScopeV1(issued:Scope):Readonly<{proof:object;revoke():void;release():void}>{
 const proof=Object.freeze({}),scope:LiveScope={issued:Object.freeze({...issued}),live:true,holding:true};scopes.set(proof,scope);
 return Object.freeze({proof,revoke(){scope.live=false;},release(){scope.holding=false;}});
}

/** ⏱️ Shared or stale waiters tempfail at the bound; cancellation wins. */
export function privateWaitDecisionV1(proof:object,current:Scope,waitSeconds:number,cancelled:boolean):"wait"|"tempfail"|"cancel"{
 if(cancelled)return "cancel";
 if(waitSeconds<120)return "wait";
 const scope=scopes.get(proof);
 if(!scope?.live||!scope.holding)return "tempfail";
 for(const field of ["attempt","store","profile","owner","generation","connection"] as const)if(scope.issued[field]!==current[field])return "tempfail";
 return "wait";
}

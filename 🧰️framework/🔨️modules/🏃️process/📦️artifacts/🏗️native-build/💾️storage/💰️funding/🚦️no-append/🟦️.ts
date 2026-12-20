/** 🚦️ Allows certification only after the actual unsuccessful funding owner has joined and closed without starting an append. */
export function nativeFundingNoAppendDecisionV1(value:Readonly<{joined:boolean;failed:boolean;entered:boolean;append:boolean;closed:boolean;known:boolean}>):boolean{return value.joined&&value.failed&&!value.entered&&!value.append&&value.closed&&value.known;}

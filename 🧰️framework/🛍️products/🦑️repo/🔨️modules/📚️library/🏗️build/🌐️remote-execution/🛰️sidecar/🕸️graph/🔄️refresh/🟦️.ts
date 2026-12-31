import policy from"./🔣️.json"with{type:"json"};

/** 🔄️ Whether the graph server starts whole reads by itself while nobody asks for one; the declared switch is the single source, a requested read never depends on it.
 * @see ./🔣️.json */
export const graphRefreshesItselfV1=(declared:Readonly<{refreshesItself:boolean}>=policy):boolean=>declared.refreshesItself;

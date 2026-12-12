import policy from "../🔣️.json" with {type:"json"};

/** 🚪️ Patterns for repo light-command doors, including declared aliases. */
export const REPO_LIGHT_WARDEN_DOORS_V1:readonly string[]=Object.freeze([`(?:^|\\s)--semio-role=door\\s+repo\\s+(?:${[...policy.light.map(row=>row.operation),...policy.aliases.filter(row=>policy.light.some(light=>light.operation===row.operation)).map(row=>row.command)].join("|")})(?:\\s|$)`]);

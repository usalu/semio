import policy from "../🔣️.json" with {type:"json"};

const operations=[...policy.light.map(row=>row.operation),...policy.aliases.filter(row=>policy.light.some(light=>light.operation===row.operation)).map(row=>row.command)];

/** 🤫️ Patterns for the quiet queries of the door policy (`tools exec --light`; the option sits before the `--` separator): the native `repo` process that runs the tool, or the bun door that stands for it. A short read-only query holds no grant by design, so the warden neither ends it nor any process below it as an unadmitted tree (exit 143) and never signals it as part of another tree.
 * @see ../🧬️schema/🔣️.json (`Quiet`) */
export const REPO_QUIET_WARDEN_DOORS_V1:readonly string[]=Object.freeze(policy.quiet.flatMap(row=>{
 const tail=`${row.command}\\s+${row.subcommand}(?:\\s+(?!--(?:\\s|$))\\S+)*?\\s+${row.option}(?:\\s|$)`;
 return [`^(?:\\S*/)?repo\\s+${tail}`,`(?:^|\\s)--semio-role=door\\s+repo\\s+${tail}`];
}));

/** 🚪️ Patterns for repo light-command doors, including declared aliases and the quiet queries.
 * @see ../🧬️schema/🔣️.json (`Light`) */
export const REPO_LIGHT_WARDEN_DOORS_V1:readonly string[]=Object.freeze([
 `(?:^|\\s)--semio-role=door\\s+repo\\s+(?:${operations.join("|")})(?:\\s|$)`,
 ...REPO_QUIET_WARDEN_DOORS_V1,
]);

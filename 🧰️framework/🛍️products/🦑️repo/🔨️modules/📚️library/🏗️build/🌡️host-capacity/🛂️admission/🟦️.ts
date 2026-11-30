import table from "./🔣️.json" with {type:"json"};

/** 🛂️ How one repo command is admitted by the machine-wide capacity gate: the operation whose catalogue estimate is reserved and whether the disk admission judges it first. */
export type BuildCommandAdmissionV1=Readonly<{operation:string;disk:boolean}>;

/** 📋️ The authored admission table: the commands and subcommands that run under a grant beside the operations of the host capacity policy. */
export type BuildCommandAdmissionTableV1=Readonly<{version:1;rows:readonly Readonly<{command:string;subcommands?:readonly string[];operation:string;disk:boolean}>[]}>;

/** 🛂️ Reads which grant a command needs from the first words of its tool-stripped arguments: the row of its command (and of its subcommand, when the row names subcommands) answers, any other command is left to the operations of the policy and a light command and any subcommand of a row that does not list it (`cache status`, `tools list`) answers undefined, so a status or a help never waits for the machine. Pure.
 * @see ./🧬️schema/🔣️.json
 * @see ./🧪️tests/🟦️.ts */
export function buildCommandAdmissionV1(args:readonly string[],rows:BuildCommandAdmissionTableV1=table as BuildCommandAdmissionTableV1):BuildCommandAdmissionV1|undefined{
 const row=rows.rows.find(candidate=>candidate.command===args[0]&&(candidate.subcommands===undefined||candidate.subcommands.includes(args[1]??"")));
 return row===undefined?undefined:Object.freeze({operation:row.operation,disk:row.disk});
}

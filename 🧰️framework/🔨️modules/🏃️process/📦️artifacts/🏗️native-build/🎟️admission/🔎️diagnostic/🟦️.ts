/** 🔎️ Formats only the request operation and the launcher's own compiler candidates. */
export function admissionDiagnosticV1(kind:unknown,launch:Readonly<{scheduler:string;wrapper:string|null}>):string{
 const operation=typeof kind==="string"&&["admit","probe","cached","recall","queue","rss","done"].includes(kind)?kind:"other";
 return `kind=${operation} scheduler=${JSON.stringify(launch.scheduler)} wrapper=${JSON.stringify(launch.wrapper)}`;
}

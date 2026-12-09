import { refuseBuildV1 } from "../../../📖️texts/🟦️.ts";
/** 🗣️ The bilingual texts of the graph generation; the schema file declares the same table and a law keeps both equal. */
export const GENERATION_MESSAGES_V1=Object.freeze({
 en:Object.freeze({
  current:"graph: serving generation {generation} without verification (graph policy current)",
  verified:"graph: generation {generation} verified, {checked} facts checked",
  waiting:"graph: waiting for the graph build of a peer ({seconds} s in the queue, generation {generation} was the newest when this command queued)",
  covered:"graph: generation {generation} was sealed by a peer after this command began and already covers it, nothing is checked again",
  pinned:"graph: generation {generation} pinned by the invoking build serves this command ({count} projects), no queue and no check of the live tree",
  building:"graph: refreshing {dirty} projects (generation {generation})",
  published:"graph: generation {generation} published, {computed} projects refreshed in {seconds} s ({carried} kept their edges)",
  indexed:"graph: fact index of generation {generation}: {rows} facts of {owners} projects, {expanded} MB expanded ({percent} % of the {limit} MB limit), {packed} MB packed",
  swept:"graph: {removed} superseded observation blocks removed ({megabytes} MB, {headers} records kept their blocks)",
  closure:"graph: {count} projects of the closure verified, no other project read",
  cold:"graph: no usable generation ({reason}), building the first one",
  stale:"graph: serving generation {generation}, sealed before the implementation or the registry of this checkout changed; repo graph --graph-policy fresh seals the current sources (graph policy current)",
  nativeDeclined:"graph: the native read of the sealed generation declined ({reason}); the command continues with the TypeScript reader",
  nativeRefused:"graph: the native read of the sealed generation was refused ({reason}); this query has no other reader and stops without an answer. Retry when the host is calm, or seal a generation with `repo graph --graph-policy=fresh`",
  planned:"graph: {count} projects planned by a child process that has exited",
  summary:"graph: {rows} stale facts ({kinds}) leave {projects} projects stale",
  reason:"graph: {project} is stale: {why}",
  reasonStamp:"the inference protocol of {inferrer} changed from {recorded} to {current}",
  reasonInput:"the input file {path} changed",
  reasonListing:"the entries of the directory {path} changed",
  reasonData:"the declared data file {path} changed",
  reasonAnalysis:"the source analysis of {path} changed",
  reasonFact:"the recorded {kind} fact of {path} changed",
  reasonDerived:"the derived result of {path} changed",
  cutoff:"graph: {questions} derived results asked again after {rows} stale facts: {held} unchanged, {changed} changed",
  reasonMembership:"the workspace file {path} was {change}",
  reasonMore:"graph: {count} more stale inputs are not listed",
  pendingCrate:"graph: the crate manifest {path} has no build project owner yet; it stays out of the graph and does not make the workspace stale until its owner row is registered (run {command})",
  withheldDependency:"graph: {project} is withheld: {source} depends on projects that this graph snapshot does not contain ({target}), created or removed while the graph was built; run the command again to include them, or remove them from the native sources of {project}",
  withheldSource:"graph: {project} is withheld: {source} could not be inferred (sha256 {sha}): {reason}; fix the cause and run the command again",
  changeAdded:"added",
  changeRemoved:"removed",
  changeChanged:"changed",
  merged:"graph: generation {generation} published, {computed} projects refreshed in {seconds} s ({carried} kept their edges) and merged onto the generation a peer published meanwhile ({theirs} projects of peers kept)",
  restored:"graph: generation {generation} ({owners} projects) restored from the remote cache, {documents} documents ({megabytes} MB) downloaded in {seconds} s, from a state {age} min old with {stale} projects stale",
  uploaded:"graph: generation {generation} ({owners} projects) uploaded to the remote cache, {documents} documents ({megabytes} MB) in {seconds} s",
  restoredHead:"graph: restored fleet head origin={origin} producerGeneration={generation} scope={scope} manifest={manifest}",
  uploadedHead:"graph: published fleet head origin={origin} producerGeneration={generation} scope={scope} manifest={manifest}",
  exchangeFailed:"graph: the remote cache did not exchange the generation ({reason}), going on without it",
  storing:"graph: all project results are in, storing {count} project fragments",
  restamped:"graph: {count} projects kept their edges: no part of the environment they read moved, nothing derived again",
  healing:"graph: {count} projects carry edges of an older environment, deriving them again under the published one",
  indexing:"graph: fragments stored, merging the facts of {count} projects into the fact index",
  resumed:"graph: generation {generation} ({owners} projects) was built by a command that was cut off and is published now; the tree is checked against it next",
  resumedWaves:"graph: {done} of {total} projects were derived by a command that was cut off, deriving the rest",
  journalsCollected:"graph: {groups} dead build journals ({files} files, {megabytes} MB) removed from the generation store, {kept} kept ({used} % of the volume in use)",
  journalsWouldCollect:"graph: {groups} dead build journals ({files} files, {megabytes} MB) would be removed from the generation store, {kept} kept ({used} % of the volume in use)",
  sealing:"graph: fact index merged, packing and publishing generation {generation}",
  sealedAge:"graph: answering from sealed generation {generation} ({owners} projects), {age} old, without verification and without inference (graph policy current)",
  projectNeverSealed:"graph: this machine holds no sealed generation of the workspace to answer {project} from, and a question about one project under graph policy current never starts the inference that would seal one. Start the whole read on purpose (repo graph --graph-policy fresh).",
  neverSealed:"graph: this machine holds no sealed generation of the whole workspace, and a question about every project never starts the hours of inference it would need.{fleet} {progress} Ask about one project (repo show project <name>), or start the whole read on purpose (repo graph --graph-policy fresh).",
  fleetHolds:" The fleet cache holds a sealed generation; the whole read fetches it first.",
  progressRunning:"The whole read of this machine is at {phase}, {done} of {total}, running for {held}.",
  progressIdle:"No whole read is running on this machine.",
  closureMissing:"graph: the sealed generation names {count} build input closure leaves that are not on this machine (first {key}, named by {projects} projects), and a question under graph policy current never rebuilds. Run repo graph --graph-policy fresh once: it obtains each leaf from the fleet cache or derives again only the {projects} projects that name them, in one round, and shows its progress.",
  closureUnrepaired:"graph: {count} build input closure leaves (first {key}, named by {projects} projects) are not on this machine, and neither the fleet cache could give them nor deriving those projects again brought them back. Check the access to the fleet cache and the sources of those projects, then ask again; every attempt keeps the leaves it recovered.",
  overlay:"graph: a whole read of this machine holds the graph custody; this command refreshed {computed} projects for itself in {seconds} s on top of the sealed generation {generation} and published nothing, so it did not wait",
  overlayFailed:"graph: the private refresh beside the whole read failed ({reason}); waiting for the custody as before",
 }),
 de:Object.freeze({
  current:"Graph: Generation {generation} wird ohne Prüfung geliefert (Graph-Richtlinie current)",
  verified:"Graph: Generation {generation} geprüft, {checked} Fakten kontrolliert",
  waiting:"Graph: wartet auf den Graph-Aufbau eines anderen Prozesses ({seconds} s in der Warteschlange, Generation {generation} war beim Einreihen die neueste)",
  covered:"Graph: Generation {generation} wurde von einem anderen Prozess nach dem Beginn dieses Befehls versiegelt und deckt ihn bereits ab, nichts wird erneut geprüft",
  pinned:"Graph: die vom aufrufenden Build gepinnte Generation {generation} bedient diesen Befehl ({count} Projekte), ohne Warteschlange und ohne Prüfung des Arbeitsbaums",
  building:"Graph: {dirty} Projekte werden erneuert (Generation {generation})",
  published:"Graph: Generation {generation} veröffentlicht, {computed} Projekte in {seconds} s erneuert ({carried} behielten ihre Kanten)",
  indexed:"Graph: Faktenindex der Generation {generation}: {rows} Fakten von {owners} Projekten, {expanded} MB entpackt ({percent} % der Grenze von {limit} MB), {packed} MB gepackt",
  swept:"Graph: {removed} überholte Beobachtungsblöcke entfernt ({megabytes} MB, {headers} Aufzeichnungen behalten ihre Blöcke)",
  closure:"Graph: {count} Projekte des Abschlusses geprüft, kein weiteres Projekt gelesen",
  cold:"Graph: keine brauchbare Generation ({reason}), die erste wird aufgebaut",
  stale:"Graph: Generation {generation} wird geliefert, sie wurde versiegelt, bevor sich Implementierung oder Registry dieses Arbeitsbaums änderten; repo graph --graph-policy fresh versiegelt die aktuellen Quellen (Graph-Richtlinie current)",
  nativeDeclined:"Graph: das native Lesen der versiegelten Generation wurde abgelehnt ({reason}); der Befehl läuft mit dem TypeScript-Leser weiter",
  nativeRefused:"Graph: das native Lesen der versiegelten Generation wurde verweigert ({reason}); diese Abfrage hat keinen anderen Leser und endet ohne Antwort. Erneut versuchen, wenn der Host ruhig ist, oder eine Generation mit `repo graph --graph-policy=fresh` versiegeln",
  planned:"Graph: {count} Projekte von einem beendeten Kindprozess geplant",
  summary:"Graph: {rows} veraltete Fakten ({kinds}) lassen {projects} Projekte veralten",
  reason:"Graph: {project} ist veraltet: {why}",
  reasonStamp:"das Inferenzprotokoll von {inferrer} wechselte von {recorded} zu {current}",
  reasonInput:"die Eingabedatei {path} hat sich geändert",
  reasonListing:"die Einträge des Verzeichnisses {path} haben sich geändert",
  reasonData:"die deklarierte Datendatei {path} hat sich geändert",
  reasonAnalysis:"die Quellanalyse von {path} hat sich geändert",
  reasonFact:"der aufgezeichnete Fakt {kind} von {path} hat sich geändert",
  reasonDerived:"das abgeleitete Ergebnis von {path} hat sich geändert",
  cutoff:"Graph: {questions} abgeleitete Ergebnisse nach {rows} veralteten Fakten erneut abgefragt: {held} unverändert, {changed} verändert",
  reasonMembership:"die Arbeitsbereichsdatei {path} wurde {change}",
  reasonMore:"Graph: {count} weitere veraltete Eingaben werden nicht aufgelistet",
  pendingCrate:"Graph: das Crate-Manifest {path} hat noch keinen Build-Projekt-Eigner; es bleibt außerhalb des Graphen und macht den Arbeitsbereich nicht veraltet, bis seine Eigner-Zeile eingetragen ist ({command} ausführen)",
  withheldDependency:"Graph: {project} wird zurückgehalten: {source} hängt von Projekten ab, die dieser Graph-Schnappschuss nicht enthält ({target}); sie wurden während des Graph-Aufbaus angelegt oder entfernt; den Befehl erneut ausführen, um sie aufzunehmen, oder sie aus den nativen Quellen von {project} entfernen",
  withheldSource:"Graph: {project} wird zurückgehalten: {source} konnte nicht abgeleitet werden (sha256 {sha}): {reason}; die Ursache beheben und den Befehl erneut ausführen",
  changeAdded:"hinzugefügt",
  changeRemoved:"entfernt",
  changeChanged:"geändert",
  merged:"Graph: Generation {generation} veröffentlicht, {computed} Projekte in {seconds} s erneuert ({carried} behielten ihre Kanten) und auf die Generation eines anderen Prozesses zusammengeführt ({theirs} Projekte anderer Prozesse übernommen)",
  restored:"Graph: Generation {generation} ({owners} Projekte) aus dem Remote-Cache wiederhergestellt, {documents} Dokumente ({megabytes} MB) in {seconds} s geladen, von einem Stand von vor {age} Min. mit {stale} veralteten Projekten",
  uploaded:"Graph: Generation {generation} ({owners} Projekte) in den Remote-Cache hochgeladen, {documents} Dokumente ({megabytes} MB) in {seconds} s",
  restoredHead:"Graph: Flottenstand wiederhergestellt origin={origin} producerGeneration={generation} scope={scope} manifest={manifest}",
  uploadedHead:"Graph: Flottenstand veröffentlicht origin={origin} producerGeneration={generation} scope={scope} manifest={manifest}",
  exchangeFailed:"Graph: der Remote-Cache hat die Generation nicht ausgetauscht ({reason}), es geht ohne sie weiter",
  storing:"Graph: alle Projektergebnisse liegen vor, {count} Projektfragmente werden gespeichert",
  restamped:"Graph: {count} Projekte behalten ihre Kanten: kein Teil der Umgebung, den sie gelesen haben, hat sich bewegt, es wird nichts neu abgeleitet",
  healing:"Graph: {count} Projekte tragen Kanten einer älteren Umgebung, sie werden unter der veröffentlichten Umgebung neu abgeleitet",
  indexing:"Graph: Fragmente gespeichert, die Fakten von {count} Projekten werden in den Faktenindex eingefügt",
  resumed:"Graph: Generation {generation} ({owners} Projekte) wurde von einem abgebrochenen Befehl aufgebaut und wird jetzt veröffentlicht; danach wird der Arbeitsbaum dagegen geprüft",
  resumedWaves:"Graph: {done} von {total} Projekten wurden von einem abgebrochenen Befehl abgeleitet, der Rest wird abgeleitet",
  journalsCollected:"Graph: {groups} tote Bau-Journale ({files} Dateien, {megabytes} MB) aus dem Generationsspeicher entfernt, {kept} behalten ({used} % des Volumens belegt)",
  journalsWouldCollect:"Graph: {groups} tote Bau-Journale ({files} Dateien, {megabytes} MB) würden aus dem Generationsspeicher entfernt, {kept} behalten ({used} % des Volumens belegt)",
  sealing:"Graph: Faktenindex zusammengeführt, Generation {generation} wird verpackt und veröffentlicht",
  sealedAge:"Graph: Antwort aus der versiegelten Generation {generation} ({owners} Projekte), {age} alt, ohne Prüfung und ohne Ableitung (Graph-Richtlinie current)",
  projectNeverSealed:"Graph: Diese Maschine hat keine versiegelte Generation des Arbeitsbereichs, aus der {project} beantwortet werden könnte, und eine Frage nach einem Projekt unter der Graph-Richtlinie current startet nie die Ableitung, die eine versiegelte Generation erzeugen würde. Starte das ganze Lesen absichtlich (repo graph --graph-policy fresh).",
  neverSealed:"Graph: Diese Maschine hat keine versiegelte Generation des ganzen Arbeitsbereichs, und eine Frage über alle Projekte startet nie die stundenlange Ableitung, die sie bräuchte.{fleet} {progress} Frage nach einem Projekt (repo show project <Name>) oder starte das ganze Lesen absichtlich (repo graph --graph-policy fresh).",
  fleetHolds:" Der Flotten-Cache hält eine versiegelte Generation; das ganze Lesen holt sie zuerst.",
  progressRunning:"Das ganze Lesen dieser Maschine steht bei {phase}, {done} von {total}, seit {held}.",
  progressIdle:"Auf dieser Maschine läuft kein ganzes Lesen.",
  closureMissing:"Graph: Die versiegelte Generation nennt {count} Quellabschluss-Blätter, die nicht auf dieser Maschine liegen (erstes {key}, genannt von {projects} Projekten), und eine Frage unter der Graph-Richtlinie current baut nie neu. Führe einmal repo graph --graph-policy fresh aus: Es holt jedes Blatt aus dem Flotten-Cache oder leitet nur die {projects} Projekte neu ab, die sie nennen, in einer Runde, und zeigt seinen Fortschritt.",
  closureUnrepaired:"Graph: {count} Quellabschluss-Blätter (erstes {key}, genannt von {projects} Projekten) liegen nicht auf dieser Maschine, und weder der Flotten-Cache konnte sie liefern noch brachte die erneute Ableitung dieser Projekte sie zurück. Prüfe den Zugriff auf den Flotten-Cache und die Quellen dieser Projekte und frage dann erneut; jeder Versuch behält die Blätter, die er zurückgeholt hat.",
  overlay:"Graph: ein ganzes Lesen dieser Maschine hält die Graph-Obhut; dieser Befehl hat {computed} Projekte für sich in {seconds} s auf der versiegelten Generation {generation} erneuert und nichts veröffentlicht, er hat also nicht gewartet",
  overlayFailed:"Graph: die private Erneuerung neben dem ganzen Lesen ist fehlgeschlagen ({reason}); es wird wie bisher auf die Obhut gewartet",
 }),
});

/** 💬️ Renders one message in the language the caller resolved with the shared resolver. */
export function renderGenerationMessageV1(key,fields,language){
 const template=GENERATION_MESSAGES_V1[language]?.[key];
 if(template===undefined)throw refuseBuildV1("invalid","graph.closed-generation-message-required",{key:String(key)});
 return template.replace(/\{([a-z]+)\}/gu,(_token,name)=>String(fields[name]));
}

/** 🚧️ The fields of the message that words one withheld project: the project, its declaring source, the projects it waits for, the start of the digest of the observed bytes and the reason it recorded (a source that does not parse, a failure of the inference itself: the file bytes are only the identity of the withholding, never the diagnosis). */
export function withheldFieldsV1(row){return{project:row.project??row.root,source:row.source,target:row.missing?.join(", ")??"",sha:row.sha256.slice(0,12),reason:String(row.reason??"").replace(/\s+/gu," ")};}

/** 🕸️ Words one withheld project in the language of the caller: the projects a test project waits for, or the source that does not parse. */
export function describeUnavailableProjectV1(row,language){return renderGenerationMessageV1(row.missing?"withheldDependency":"withheldSource",withheldFieldsV1(row),language);}

/** ⏳️ Words an age in seconds as days, hours and minutes (`3 d 4 h 12 min`, `45 s` below one minute); the units read the same in English and German. */
export function generationAgeTextV1(seconds){
 const total=Math.max(0,Math.floor(seconds)),days=Math.floor(total/86400),hours=Math.floor(total%86400/3600),minutes=Math.floor(total%3600/60);
 if(total<60)return total+" s";
 return[days?days+" d":"",days||hours?hours+" h":"",minutes+" min"].filter(Boolean).join(" ");
}

/** 📣️ Announces the settled current-catalogue result with its original published generation age. */
export function announceCurrentCatalogueV1({generation,owners,modifiedMs,stale},say,now=Date.now()){
 say(stale?"stale":"current",{generation});
 if(modifiedMs!==null)say("sealedAge",{generation,owners,age:generationAgeTextV1(Math.max(0,Math.round((now-modifiedMs)/1000)))});
}

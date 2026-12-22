# 🔄️ Native

The native daemon binary of a machine: how it is staged, published to the fleet, promoted, withdrawn and adopted.
Schema: `🧬️schema/🔣️.json` (`Publication`, `Record`, `RecordRelease`, `NativeInputs`, `Promotion`, `Withdrawal`, `Prune`, `Upgrade`).

## 📦️ Packages

- `📦️packages/🦀️rust`: `semio-framework-replica-native`, with the publication in `📤️publication/🦀️.rs`.
- The boot program twin, in `../🥾️entry/🟨️.mjs`: `publishNativeV1`, `promoteNativeV1`, `withdrawNativeV1`, `nativeKeptV1`, `nativeUpgradeV1`.

## 🔐️ Trust rule: adoptable native bytes (EN)

**Who may publish adoptable bytes.**
- Only the server of a group, the origin `<group>-server`, publishes native bytes that a worker may run without compiling them itself.
- The rule lives in `nativeReleaseOriginV1` and `nativeReleaseServerV1` (`💻️client/🔌️mcp/📥️installation/🟦️.ts`).
- A worker never publishes a native record or a green generation. If it builds, it builds locally only.
- A record that any other origin published is never adopted as foreign bytes, whatever its receipt says. That includes a worker of the group and the server of another group.

**What a worker checks before it runs them** (`💻️client/🔌️mcp/📥️installation/🛬️adoption`). These checks run in order, newest record first; the first record that passes all of them is adopted.
1. **Promoted.** The record carries a promotion marker whose proof holds (`Promotion`). That is the trial proof: a daemon ran the binary healthy for the promotion dwell, or a landed flight promoted it.
2. **Not withdrawn.** The record carries no withdrawal marker that holds (`Withdrawal`).
3. **Published by the server.** The record's `publisher` is the server of the worker's own group.
4. **Release members intact.**
   - `release.json` names the receipt, the dispatcher and the native inputs by their sha256.
   - The binary has the size and sha256 of its record.
   - The server's receipt (`release-source.json`) verifies the binary and its dispatcher through `verifyNativeReleaseReceiptV1`.
5. **Same tree.**
   - The native inputs name the receipt's source cut.
   - `readyNativeInputDigestV1(workerTree, inputs)` equals their digest.
6. **Own signature.**
   - The worker re-signs both executables with its own machine identity through `signedReleaseBinaryV1`. That step refuses a copy that does not have exactly the receipt's bytes.
   - It proves the signature with its own pin (`releaseArtifactSigningV1().verify`).
   - It writes the receipt of the bytes it signed and checks that receipt like a built one.
   - The server's signature is replaced, never accepted. No foreign signature ever runs.

If any check fails, the worker compiles itself, locally and unpublished. It says the reason once, in English and German (`Reason` of the adoption schema).

**Green generations are CLI releases** (`💻️client/🔌️mcp/🔨️build/🟢️green`, `greenAdoptionRefusalV1`, `resignGreenPayloadV1`; see "CLI releases" below). A worker takes the server-built payload of a green generation only when all of these hold:
- the receipt's `publisher` is its own group server;
- that server did not withdraw the binary;
- the server's `release-source.json` verifies the restored bytes.

A daemon promotion is not needed. The worker then re-signs the payload, proves it with its own pin and writes its own receipt, exactly as in step 6. That receipt names in `adopted` the generation, the server frontend and the server receipt it re-signed, so a later install counts the installed generation as current and neither restores nor signs again. Payloads that its own pin already proves are taken as before. Every other payload is rejected with its reason in both languages.

**Withdrawal and pruning.**
- `withdraw` (`boot.mjs withdraw --sha256 … --reason …`) marks a record so that it is never promoted, staged or adopted again.
- A daemon that runs a withdrawn binary goes back to the newest promoted record.
- Pruning keeps the newest `keep` records and, in addition, the newest promoted record that is not withdrawn.

## 🔐️ Vertrauensregel: übernehmbare native Bytes (DE)

**Wer übernehmbare Bytes veröffentlichen darf.**
- Nur der Server einer Gruppe, der Ursprung `<group>-server`, veröffentlicht native Bytes, die ein Arbeiter ausführen darf, ohne sie selbst zu kompilieren.
- Die Regel steht in `nativeReleaseOriginV1` und `nativeReleaseServerV1`.
- Ein Arbeiter veröffentlicht nie einen nativen Eintrag oder eine grüne Generation. Baut er, dann nur lokal.
- Ein Eintrag, den irgendein anderer Ursprung veröffentlicht hat, wird nie als fremde Bytes übernommen, was auch immer sein Nachweis sagt. Das gilt für einen Arbeiter der Gruppe ebenso wie für den Server einer anderen Gruppe.

**Was ein Arbeiter prüft, bevor er sie ausführt.** Die Prüfungen laufen in dieser Reihenfolge, der neueste Eintrag zuerst; der erste Eintrag, der alle besteht, wird übernommen.
1. **Befördert.** Der Eintrag trägt eine gültige Beförderungsmarkierung (`Promotion`). Das ist der Probebeweis: ein Daemon hat die Binärdatei die Mindestzeit gesund betrieben, oder ein gelandeter Flug hat sie befördert.
2. **Nicht zurückgezogen.** Der Eintrag trägt keine gültige Rückzugsmarkierung (`Withdrawal`).
3. **Vom Server veröffentlicht.** `publisher` des Eintrags ist der Server der eigenen Gruppe des Arbeiters.
4. **Release-Teile intakt.**
   - `release.json` nennt Nachweis, Starter und native Eingaben mit ihrem sha256.
   - Die Binärdatei hat Größe und sha256 ihres Eintrags.
   - Der Nachweis des Servers (`release-source.json`) bestätigt Binärdatei und Starter über `verifyNativeReleaseReceiptV1`.
5. **Gleicher Baum.**
   - Die nativen Eingaben nennen den Quellstand des Nachweises.
   - `readyNativeInputDigestV1(Arbeiterbaum, Eingaben)` ist gleich ihrem Digest.
6. **Eigene Signatur.**
   - Der Arbeiter signiert beide Binärdateien mit seiner eigenen Maschinenidentität über `signedReleaseBinaryV1`. Dieser Schritt verweigert eine Kopie, die nicht genau die Bytes des Nachweises hat.
   - Er beweist die Signatur mit seiner eigenen Kennung.
   - Er schreibt den Nachweis der von ihm signierten Bytes und prüft ihn wie einen gebauten.
   - Die Signatur des Servers wird ersetzt, nie angenommen. Keine fremde Signatur wird je ausgeführt.

Schlägt eine Prüfung fehl, kompiliert der Arbeiter selbst, lokal und unveröffentlicht. Er meldet den Grund einmal, auf Englisch und Deutsch.

**Grüne Generationen sind CLI-Freigaben** (siehe „CLI-Freigaben“ unten). Ein Arbeiter übernimmt die vom Server gebauten Nutzdaten einer grünen Generation nur, wenn alles davon gilt:
- `publisher` des Belegs ist der Server seiner Gruppe;
- dieser Server hat die Binärdatei nicht zurückgezogen;
- `release-source.json` des Servers bestätigt die wiederhergestellten Bytes.

Eine Beförderung für den Dienst ist nicht nötig. Danach signiert der Arbeiter die Nutzdaten neu, beweist sie mit seiner eigenen Kennung und schreibt seinen eigenen Nachweis, genau wie in Schritt 6.

**Rückzug und Bereinigung.**
- `withdraw` markiert einen Eintrag so, dass er nie wieder befördert, bereitgestellt oder übernommen wird.
- Ein Daemon, der eine zurückgezogene Binärdatei ausführt, kehrt zum neuesten beförderten Eintrag zurück.
- Die Bereinigung behält die neuesten `keep` Einträge und zusätzlich den neuesten beförderten, nicht zurückgezogenen.

## 🧪️ Tests

- `📤️publication/🧪️tests/🦀️.rs` and `🧪️tests/🦀️.rs` play the shared fixture `🧪️tests/🧫️fixtures/🔣️.json`. The Python oracle `🧪️tests/🐍️.py` plays the same rows.
- `../🥾️entry/🧪️tests/🧬️native.ts` and `🚮️withdrawal.ts` play them for the boot program twin.
- The adoption rule has its own rows, an oracle and an end-to-end test in `💻️client/🔌️mcp/📥️installation/🛬️adoption/🧪️tests`.

## 🧲️ CLI releases (EN)

A CLI release is not a daemon promotion. Schema and rule: `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit`.

- A worker's installed command **fits** when the contracts recorded for its binary equal the seven contract files of the checkout (the run-many and watch schemas included; the ledger row format is part of the host-capacity contract). Workspace declarations are pinned subtrees no released binary can prove yet. A fitting command is kept; nothing is compiled or installed.
- A command that does not fit takes the newest CLI release that fits: a green receipt of the group server with a proven signature and a passed smoke. `promoted.json` is neither needed nor written; a withdrawn binary is refused.
- Without a fitting release the worker keeps its command, reports `awaiting-release` and stays ready. A failed adoption, a stale-launcher refusal and an unknown verb end the same way. The background self-reinstall of the server publishes no CLI release. It compiles only without any command, or when an agent runs `repo run repo-mcp:install` itself.
- **The same contract is necessary, not sufficient.** Live TypeScript that calls a native verb or argument the released command lacks changes a contract file in the same change. The test of the fit module refuses a native verb that `Policy.verbs` does not list; it cannot see arguments, so their author changes the contract.

## 🧲️ CLI-Freigaben (DE)

Eine CLI-Freigabe ist keine Beförderung für den Dienst. Schema und Regel: `🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🧲️fit`.

- Der installierte Befehl eines Arbeiters **passt**, wenn die für seine Binärdatei festgehaltenen Verträge den sieben Vertragsdateien des Checkouts gleichen (die Schemata von run-many und watch eingeschlossen; das Format der Buchzeilen gehört zum Vertrag der Rechnerkapazität). Arbeitsbereichs-Deklarationen sind festgehaltene Teilbäume, die noch keine freigegebene Binärdatei beweisen kann. Ein passender Befehl bleibt; nichts wird kompiliert oder installiert.
- Ein unpassender Befehl übernimmt die neueste passende CLI-Freigabe: einen grünen Beleg des Gruppenservers mit bewiesener Signatur und bestandener Rauchprobe. `promoted.json` wird weder gebraucht noch geschrieben; eine zurückgezogene Binärdatei wird abgelehnt.
- Ohne passende Freigabe behält der Arbeiter seinen Befehl, meldet `awaiting-release` und bleibt bereit. Eine gescheiterte Übernahme, eine Verweigerung wegen veralteten Starters und ein unbekanntes Verb enden ebenso. Die Selbstneuinstallation des Servers im Hintergrund veröffentlicht keine CLI-Freigabe. Er kompiliert nur ohne jeden Befehl oder wenn ein Agent `repo run repo-mcp:install` selbst ausführt.
- **Der gleiche Vertrag ist notwendig, nicht hinreichend.** Aktuelles TypeScript, das ein natives Verb oder Argument aufruft, das dem freigegebenen Befehl fehlt, ändert im selben Zug eine Vertragsdatei. Der Test des Fit-Moduls lehnt ein natives Verb ab, das `Policy.verbs` nicht nennt; Argumente sieht er nicht, deren Autor ändert den Vertrag.

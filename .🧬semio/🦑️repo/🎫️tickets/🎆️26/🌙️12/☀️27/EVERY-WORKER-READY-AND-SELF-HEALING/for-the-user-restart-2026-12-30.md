# Six Macs receive, but do not send

DRAFT, 30 December 2026. **Please do not restart anything yet.** We tell you per Mac when it is safe.

## English

> **30 December, 06:35:** no Mac is copied completely in the strict sense. Left out are files over 1 MB, ticket folders, folders unchanged for 14 days and some older edits; the newest edits may have gaps too and are being copied again.

**What is wrong.** g1-m02, m06, m11, m17, m20 and m22 take in changes from the others, but what is written on them stays there. When their file sync last started, it could not read its permission to send, and it does not ask again.

**What helps.** Starting the file sync once more, one Mac at a time. We expect it to ask again then. It may fail again; then nothing is worse than before.

**Why not at once.** Together at least 17,600 files wait there. For at least 250 of them, somebody else has changed the shared version in the meantime. Old text could then replace newer text on all Macs. We bring the waiting work in first, g1-m22 first, it has the fewest.

**What you do, once we say "g1-m22 is ready":**
1. Save your work on that Mac and stop editing there.
2. On the hub, run:
   ```bash
   repo fleet mesh call g1-m22 restart-replica
   ```
3. Tell us. We check whether it sends, and what.

**What you see.** Nothing on the screen. For some minutes changes arrive later. Then files from that Mac begin to appear on the others.

**The way back.** A start cannot be undone. If a wrong text goes out, we put the newer one back; the shared store has kept the earlier versions we looked up so far, but we cannot promise it for every file. That is why the waiting work comes first.

**g1-m08 belongs on this list too, for another reason:** it is in the middle of a reset and holds the most unsent work. It can start sending old texts even without a restart. Please leave it running and start no program for the sync there; we ask you about it separately.

**Until then:** please do not restart these seven Macs, and postpone macOS updates on them. A restart starts the sync too.

**One question for you now.** The repair program may restart or reset these six by itself when they are silent for 10 to 20 minutes. A reset puts the shared version over unsent files; copies are kept on that Mac. **May we keep the repair program away from these six and g1-m08 until their work is in?** They then also get no automatic disk clean-up.

## Deutsch

> **30. Dezember, 06:35:** Kein Mac ist im strengen Sinn vollständig kopiert. Es fehlen Dateien über 1 MB, Ticket-Ordner, seit 14 Tagen unveränderte Ordner und einige ältere Änderungen; auch bei den neuesten Änderungen kann es Lücken geben, sie werden noch einmal kopiert.

**Was nicht stimmt.** g1-m02, m06, m11, m17, m20 und m22 übernehmen Änderungen der anderen, aber was auf ihnen geschrieben wird, bleibt dort. Beim letzten Start konnte ihr Dateiabgleich seine Erlaubnis zum Senden nicht lesen, und er fragt nicht noch einmal.

**Was hilft.** Den Dateiabgleich noch einmal starten, ein Mac nach dem anderen. Wir erwarten, dass er dann erneut fragt. Es kann wieder misslingen; dann ist nichts schlechter als vorher.

**Warum nicht sofort.** Zusammen warten dort mindestens 17.600 Dateien. Bei mindestens 250 davon hat inzwischen jemand anderes die gemeinsame Fassung geändert. Alter Text könnte dann auf allen Macs neueren ersetzen. Wir bringen zuerst die wartende Arbeit ein, g1-m22 zuerst, dort ist es am wenigsten.

**Was Sie tun, sobald wir sagen „g1-m22 ist bereit“:**
1. Arbeit auf diesem Mac sichern und dort nichts mehr bearbeiten.
2. Auf dem Hub ausführen:
   ```bash
   repo fleet mesh call g1-m22 restart-replica
   ```
3. Bescheid geben. Wir prüfen, ob er sendet und was.

**Was Sie sehen.** Auf dem Bildschirm nichts. Einige Minuten kommen Änderungen später an. Dann erscheinen Dateien dieses Macs auf den anderen.

**Der Weg zurück.** Ein Start lässt sich nicht rückgängig machen. Geht ein falscher Text hinaus, legen wir den neueren zurück; die früheren Fassungen, die wir bisher gesucht haben, waren im gemeinsamen Speicher noch da, für jede Datei können wir das nicht versprechen. Deshalb kommt die wartende Arbeit zuerst.

**g1-m08 gehört auch auf diese Liste, aus einem anderen Grund:** Er steckt mitten in einem Zurücksetzen und hält die meiste nicht gesendete Arbeit. Er kann auch ohne Neustart anfangen, alte Texte zu senden. Bitte lassen Sie ihn laufen und starten Sie dort kein Programm für den Abgleich; dazu fragen wir Sie gesondert.

**Bis dahin:** Bitte starten Sie diese sieben Macs nicht neu und verschieben Sie dort macOS-Updates. Ein Neustart startet auch den Abgleich.

**Eine Frage an Sie, jetzt.** Das Reparaturprogramm darf diese sechs von selbst neu starten oder zurücksetzen, wenn sie 10 bis 20 Minuten still sind. Ein Zurücksetzen legt die gemeinsame Fassung über nicht gesendete Dateien; Kopien bleiben auf dem Mac. **Dürfen wir das Reparaturprogramm von diesen sechs und g1-m08 fernhalten, bis ihre Arbeit eingebracht ist?** Sie bekommen dann auch keine automatische Plattenbereinigung.

# The repair program must no longer harm your work

29 and 30 December 2026. DRAFT, nothing is installed. The new version is tested outside your project; its native part is not compiled yet.

## English

> **30 December, 06:35:** no Mac is copied completely in the strict sense. Left out are files over 1 MB, ticket folders, folders unchanged for 14 days and some older edits; the newest edits may have gaps too and are being copied again.

**What goes wrong.** A repair program on all your machines can replace work you have not sent yet:
- **It sends unchanged files again to all machines**, about 11,000 times since 25 December. Tonight that replaced a line on g1-m17 and seven project files on g1-m01.
- **It resets machines that are only slow**, tonight g1-m15. It ordered 306 resets since 17 December, at least 37 without the restart its rule asks for first.

The replaced texts we checked were kept. We do not know whether that is true for every case.

**What changes.** It sends no unchanged files any more and resets no machine by itself; it tells you which one needs help. The file sync no longer replaces an unsent change with an unchanged file.

**Another reason for the new file sync: g1-m15 and g1-m18 are slow.** In the night of 30 December one round of the sync took 1 to 6 minutes there; g1-m03 and g1-m07 needed 1 to 2 minutes at 03:49. On most other machines it takes seconds.
- **What you notice:** changes from your other machines arrive late, on g1-m15 the energy work more than half an hour after it landed. You then edit older texts. Your own changes still went out quickly: half of 89 energy files within about a minute, the slowest after three.
- **Why, most likely:** in every round the sync goes through your new files that it holds back and asks the project's history about them again, which is slow. After that it has little time left to take in: about 16 files a round, unless more than 2,000 are waiting.
- **What we did meanwhile:** we put 200 of g1-m15's held-back files into the shared version. When it had taken them in, it sent 147 more by itself, and a round took 1 second instead of 100. The same with 972 files of g1-m18: from 6 minutes to a few seconds at 04:14. That helps until new files pile up again; we now do it by itself for every machine that gets slow.
- **What the new version does:** it asks the history beside its work, keeps the answers, and takes in files for as long as it was sending, up to 20 seconds.
- **How sure this is:** the times are measured. The cause fits what happened on g1-m15 and g1-m18; the cure comes from reading the source, which is newer than the program running on your machines. At least g1-m07 is slow without holding back new files, so there is a second cause we do not know yet. The first machine would show how much the new version helps.

**First yes: one quiet machine.** You start the new file sync there with one command. We watch it for some hours. Its own unsent changes are then better protected; the repair programs stay as they are.

**Second yes: all machines.** Before anything else we copy all unsent work again and prove that each copy is complete. Then the new repair program runs for an hour on g1-m21 alone; it must send nothing and reset nothing there. After that all machines switch by themselves, probably within minutes, with a restart of the file sync each. Files wait about two minutes then (measured once, on the hub). You are protected fully only when the last machine has switched.

**Taking it back:** the previous version, with one more restart per machine.

**Open:** g1-m14, which you closed, and g1-m05, which has not reported since this afternoon. They need a decision of their own.

## Deutsch

> **30. Dezember, 06:35:** Kein Mac ist im strengen Sinn vollständig kopiert. Es fehlen Dateien über 1 MB, Ticket-Ordner, seit 14 Tagen unveränderte Ordner und einige ältere Änderungen; auch bei den neuesten Änderungen kann es Lücken geben, sie werden noch einmal kopiert.

**Was schiefgeht.** Ein Reparaturprogramm auf allen Ihren Rechnern kann Arbeit ersetzen, die Sie noch nicht gesendet haben:
- **Es schickt unveränderte Dateien erneut an alle Rechner**, etwa 11.000-mal seit dem 25. Dezember. Heute Abend ersetzte das eine Zeile auf g1-m17 und sieben Projektdateien auf g1-m01.
- **Es setzt Rechner zurück, die nur langsam sind**, heute Abend g1-m15. Seit dem 17. Dezember hat es 306-mal ein Zurücksetzen angeordnet, mindestens 37-mal ohne den Neustart, den seine Regel vorher verlangt.

Die ersetzten Texte, die wir geprüft haben, blieben erhalten. Ob das für jeden Fall gilt, wissen wir nicht.

**Was sich ändert.** Es schickt keine unveränderten Dateien mehr und setzt keinen Rechner mehr von sich aus zurück; es sagt Ihnen, welcher Hilfe braucht. Der Dateiabgleich ersetzt eine nicht gesendete Änderung nicht mehr durch eine unveränderte Datei.

**Ein weiterer Grund für den neuen Dateiabgleich: g1-m15 und g1-m18 sind langsam.** In der Nacht zum 30. Dezember brauchte eine Runde des Abgleichs dort 1 bis 6 Minuten; g1-m03 und g1-m07 brauchten um 03:49 Uhr 1 bis 2 Minuten. Auf den meisten anderen Rechnern sind es Sekunden.
- **Was Sie merken:** Änderungen von Ihren anderen Rechnern kommen spät an, auf g1-m15 die Energy-Arbeit mehr als eine halbe Stunde nach dem Einspielen. Sie bearbeiten dann ältere Texte. Ihre eigenen Änderungen gingen trotzdem schnell hinaus: die Hälfte von 89 Energy-Dateien innerhalb von etwa einer Minute, die langsamste nach drei.
- **Warum, sehr wahrscheinlich:** In jeder Runde geht der Abgleich Ihre neuen Dateien durch, die er zurückhält, und fragt die Projektgeschichte erneut danach; das ist langsam. Danach bleibt ihm wenig Zeit zum Übernehmen: etwa 16 Dateien pro Runde, außer es warten mehr als 2.000.
- **Was wir inzwischen getan haben:** Wir haben 200 der zurückgehaltenen Dateien von g1-m15 in die gemeinsame Fassung gebracht. Als er sie übernommen hatte, schickte er 147 weitere von selbst, und eine Runde dauerte 1 Sekunde statt 100. Ebenso bei 972 Dateien von g1-m18: von 6 Minuten auf wenige Sekunden um 04:14 Uhr. Das hilft, bis sich wieder neue Dateien stauen; wir tun es jetzt von selbst für jeden Rechner, der langsam wird.
- **Was die neue Fassung macht:** Sie fragt die Geschichte neben der Arbeit, behält die Antworten und übernimmt Dateien so lange, wie sie gesendet hat, höchstens 20 Sekunden.
- **Wie sicher das ist:** Die Zeiten sind gemessen. Die Ursache passt zu dem, was auf g1-m15 und g1-m18 geschah; die Abhilfe stammt aus dem Lesen des Quelltexts, der neuer ist als das Programm auf Ihren Rechnern. Mindestens g1-m07 ist langsam, ohne neue Dateien zurückzuhalten; es gibt also eine zweite Ursache, die wir noch nicht kennen. Der erste Rechner würde zeigen, wie viel die neue Fassung hilft.

**Erstes Ja: ein ruhiger Rechner.** Sie starten dort den neuen Dateiabgleich mit einem Befehl. Wir beobachten ihn einige Stunden. Seine eigenen nicht gesendeten Änderungen sind dann besser geschützt; die Reparaturprogramme bleiben, wie sie sind.

**Zweites Ja: alle Rechner.** Zuerst kopieren wir alle nicht gesendete Arbeit noch einmal und weisen nach, dass jede Kopie vollständig ist. Dann läuft das neue Reparaturprogramm eine Stunde lang nur auf g1-m21; es darf dort nichts senden und nichts zurücksetzen. Danach stellen sich alle Rechner von selbst um, vermutlich innerhalb von Minuten, jeder mit einem Neustart des Dateiabgleichs. So lange warten Dateien etwa zwei Minuten (einmal gemessen, auf dem Hub). Ganz geschützt sind Sie erst, wenn der letzte Rechner umgestellt ist.

**Zurücknehmen:** die bisherige Fassung, mit einem weiteren Neustart je Rechner.

**Offen:** g1-m14, den Sie geschlossen haben, und g1-m05, der sich seit heute Nachmittag nicht gemeldet hat. Beide brauchen eine eigene Entscheidung.

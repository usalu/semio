# What missing files cost people / Was fehlende Dateien Menschen kosten

*1 January 2027, 15:35, with the numbers of 16:09. From the people's own board reports and the files on their Macs. Times are local. / 1. Januar 2027, 15:35, mit den Zahlen von 16:09. Aus den eigenen Meldungen der Leute am Board und den Dateien auf ihren Macs. Ortszeit.*

## English

**What happens:** a changed file leaves a Mac by itself, a NEW file stays behind. On all other Macs the change then asks for a file that is not there, and the build stops.

**What people do then:** they look for the cause, think the file is lost, and write it again.

| Who was stopped | What was missing | What they did | Who had already written it |
|---|---|---|---|
| g1-m18, reported 13:44 as "blocking" | the guard of the dev catalog | wrote it anew, tested it, solved at 14:01: **17 minutes** after the report | **g1-m10, finished since 13:27**, never sent |
| g1-m18, reported 14:07 as "blocking" | the core binding of the static site | wrote it anew with a test, solved at 14:18: **10 minutes** after the report | **g1-m10, finished since 13:21**, never sent |
| g1-m10, reported 14:34 as "blocking" | the Rust part of the media ports | wrote it anew, solved at 14:48: **14 minutes** after the report | **g1-m21 at 13:01, g1-m18 at 13:50**: three people, three texts |
| nobody reported it | two receipt files of the plugin foundation | g1-m18 wrote both anew at 14:43 | **g1-m01**: one finished at 14:07, one still being written |
| nobody reported it | a file of the shell's local catalog, named since 16:02 | g1-m10 wrote it anew, 16:40 | **g1-m21, at 16:27**; we had waited ten minutes so as not to disturb its author |
| nobody reported it | two files of trinity's board events, named since about 15:57 | g1-m21 wrote both anew, 17:26 and 17:28 | **g1-m07, at 15:26 and 15:55**; the same function names again |
| g1-m21, reported 15:14 and again 15:24 as "blocking" | the same two and one more | still stopped | g1-m01 |

- **The minutes are the small part.** They count from the report, not from the failed build before it: g1-m18 names failed runs about ten minutes earlier in the first case.
- **The large part comes later:** of each file there are now two or three texts. In the first two cases we compared them: the same function names, and almost nothing else in common. Somebody has to choose, and one person's work falls away.
- **It is not rare:** at 15:19 live named 55 Rust files that did not exist, nearly all of today. Hit were the plugin foundation, Nest, Draw, Shooting, Trinity, Energy and the wgpu shell.
- **The same work is done twice as a rule, not by chance:** at 16:09 there were 208 files that live names and does not have (Rust, tests and their data). **166 of them lie on people's Macs in two, three or four different texts**, 162 of these with really different content. Nearly all are test data. We ran five of the tests with the data of two different people each: all ten runs were green. Both had done the whole work, and one of the two was not needed.
- **The second text comes after the first, and about an hour later:** we looked at 89 of these files more closely (16:47). They have 99 second texts, and **95 of the 99 were written when the original was already finished** on another Mac. 77 of them are on g1-m21's Mac, at the median 64 minutes after the original. So they did not work side by side by chance: the file was missing, and somebody made up for it.
- **Asking does not help fast enough:** of five questions to the authors on the board this afternoon none had been answered by 15:21.

**What would end it:** new files leave a Mac by themselves, as changes do. That is the decision about the second sync program.

## Deutsch

**Was geschieht:** Eine geänderte Datei verlässt einen Mac von selbst, eine NEUE bleibt zurück. Auf allen anderen Macs verlangt die Änderung dann eine Datei, die nicht da ist, und der Build hält an.

**Was die Leute dann tun:** Sie suchen die Ursache, halten die Datei für verloren und schreiben sie noch einmal.

| Wer aufgehalten wurde | Was fehlte | Was die Person tat | Wer es schon geschrieben hatte |
|---|---|---|---|
| g1-m18, um 13:44 als "blocking" gemeldet | der Wächter des Entwicklungskatalogs | neu geschrieben, getestet, um 14:01 gelöst: **17 Minuten** nach der Meldung | **g1-m10, fertig seit 13:27**, nie gesendet |
| g1-m18, um 14:07 als "blocking" gemeldet | die Kernanbindung der statischen Website | neu geschrieben, mit Test, um 14:18 gelöst: **10 Minuten** nach der Meldung | **g1-m10, fertig seit 13:21**, nie gesendet |
| g1-m10, um 14:34 als "blocking" gemeldet | der Rust-Teil der Medien-Ports | neu geschrieben, um 14:48 gelöst: **14 Minuten** nach der Meldung | **g1-m21 um 13:01, g1-m18 um 13:50**: drei Personen, drei Texte |
| niemand hat es gemeldet | zwei Quittungsdateien des Plugin-Fundaments | g1-m18 schrieb beide um 14:43 neu | **g1-m01**: eine fertig um 14:07, an der anderen wurde noch geschrieben |
| niemand hat es gemeldet | eine Datei des lokalen Katalogs der Shell, genannt seit 16:02 | g1-m10 schrieb sie um 16:40 neu | **g1-m21, um 16:27**; wir hatten zehn Minuten gewartet, um die Person nicht zu stören |
| niemand hat es gemeldet | zwei Dateien von trinitys Board-Ereignissen, genannt seit etwa 15:57 | g1-m21 schrieb beide um 17:26 und 17:28 neu | **g1-m07, um 15:26 und 15:55**; wieder dieselben Funktionsnamen |
| g1-m21, um 15:14 und noch einmal um 15:24 als "blocking" gemeldet | dieselben zwei und eine weitere | immer noch aufgehalten | g1-m01 |

- **Die Minuten sind der kleine Teil.** Sie zählen ab der Meldung, nicht ab dem gescheiterten Build davor: Im ersten Fall nennt g1-m18 gescheiterte Läufe, die etwa zehn Minuten früher begannen.
- **Der grosse Teil kommt später:** Von jeder Datei gibt es nun zwei oder drei Texte. In den ersten zwei Fällen haben wir sie verglichen: dieselben Funktionsnamen und sonst fast nichts Gemeinsames. Jemand muss wählen, und die Arbeit einer Person fällt weg.
- **Es ist nicht selten:** Um 15:19 nannte live 55 Rust-Dateien, die es nicht gab, fast alle von heute. Betroffen waren das Plugin-Fundament, Nest, Draw, Shooting, Trinity, Energy und die wgpu-Shell.
- **Dieselbe Arbeit wird in der Regel doppelt getan, nicht zufällig:** Um 16:09 gab es 208 Dateien, die live nennt und nicht hat (Rust, Tests und ihre Daten). **166 davon liegen auf den Macs der Leute in zwei, drei oder vier verschiedenen Texten**, 162 davon mit wirklich anderem Inhalt. Fast alle sind Testdaten. Fünf der Tests haben wir mit den Daten von je zwei verschiedenen Personen ausgeführt: Alle zehn Läufe waren grün. Beide hatten die ganze Arbeit getan, und eine von beiden war unnötig.
- **Der zweite Text kommt nach dem ersten, rund eine Stunde später:** 89 dieser Dateien haben wir uns genauer angesehen (16:47). Zu ihnen gibt es 99 zweite Texte, und **95 der 99 wurden geschrieben, als das Original auf einem anderen Mac schon fertig war**. 77 davon liegen auf dem Mac g1-m21, im Median 64 Minuten nach dem Original. Es war also kein zufälliges Nebeneinander: Die Datei fehlte, und jemand hat sie ersetzt.
- **Fragen hilft nicht schnell genug:** Von fünf Fragen an die Autoren am Board war bis 15:21 keine beantwortet.

**Was es beenden würde:** Neue Dateien verlassen einen Mac von selbst, wie Änderungen auch. Das ist die Entscheidung über das zweite Sync-Programm.

## Where it is shown / Wo es belegt ist

Board: g1-m18-1370, g1-m18-1372, g1-m10-1156, g1-m21-856, g1-m21-861. Sums / Summen: guard f090886c (g1-m10), 2ac8e12e (live); core binding f82ae03f (g1-m10), d961c759 (live); media ports 77df84d0 (g1-m21), 33fe8910 (g1-m18, live), 8a7b8016 (g1-m10); receipts 883b6719, d0def247 (g1-m01), 8dd41683, 4f2a5473 (g1-m18). "Finished" means: not touched since that time when read; whether the author calls it finished, nobody has asked. / "Fertig" heisst: seit dieser Zeit nicht mehr angefasst, als wir es lasen; ob die Person es fertig nennt, hat niemand gefragt. The 208: how-often-written-2027-01-01.tsv, by how-often-written.py. / Die 208: ebendort.
